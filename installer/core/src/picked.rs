//! What a file is that an owner gives, and which of the chosen firmwares it can be.
//!
//! What stands against a file goes by its bytes, and by the name and the version that the firmware itself has in it. The name under
//! which the owner gives it changes nothing of that.
use std::fmt;

use sha2::{Digest, Sha256};

use crate::add::{AddRefusal, Released};
use crate::marks::{of_another, Mark};
use crate::names;
use crate::package::{self, PackageRefusal};
use crate::profile::Profile;
use crate::releases::{not_seen, Firmware, Known, Offered};
use crate::revisions::Revisions;
use crate::tried::{tried, How};

/// Why a file is not taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PickedRefusal {
    /// It is longer than the whole flash of the reader.
    TooLong,
    /// It is an archive.
    Archive,
    /// No firmware is taken from it.
    Package(PackageRefusal),
    /// The firmware does not fit this reader.
    Firmware(AddRefusal),
    /// It has the mark of another model.
    ForAnother {
        /// The mark.
        mark: Mark,
        /// The model of this reader, as its owner picked it.
        picked: String,
    },
    /// The firmware was tried after the boot menu and not seen to work.
    NotSeenToWork {
        /// Whether it is the very file that was tried. Else it calls itself by the same name and version.
        is_that_file: bool,
        /// Its version.
        version: String,
        /// What was seen, and the way there is.
        way: String,
    },
}

impl fmt::Display for PickedRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLong => {
                f.write_str("the file is longer than everything on this reader, so it is no firmware for it")
            }
            Self::Archive => f.write_str("the file is an archive. Unpack it, and give the firmware that is in it"),
            Self::Package(why) => why.fmt(f),
            Self::Firmware(why) => why.fmt(f),
            Self::ForAnother { mark, picked } => write!(f, "{}", for_another("the firmware in it", mark, picked)),
            Self::NotSeenToWork { is_that_file, version, way } => {
                let it = if *is_that_file { "this firmware" } else { "a firmware that calls itself like this one" };
                write!(f, "{it}, {version}, was not seen to work with the boot menu. {way}")
            }
        }
    }
}

impl std::error::Error for PickedRefusal {}

/// Why a file is not taken, as far as an owner has to tell it from another reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// It is cut off or changed.
    Damaged,
    /// It is for another model.
    Model,
    /// It does not go into a slot.
    Long,
    /// This version was not seen to work with the boot menu.
    Version,
    /// There is no firmware in it that can be taken.
    None,
}

impl PickedRefusal {
    /// The kind of it.
    #[must_use]
    pub fn fault(&self) -> Fault {
        match self {
            Self::TooLong | Self::Firmware(AddRefusal::TooLong { .. }) => Fault::Long,
            Self::Package(PackageRefusal::Damaged) | Self::Firmware(AddRefusal::Damaged) => Fault::Damaged,
            Self::ForAnother { .. } | Self::Firmware(AddRefusal::OtherChip | AddRefusal::OtherRevision) => Fault::Model,
            Self::NotSeenToWork { .. } => Fault::Version,
            Self::Archive | Self::Package(_) | Self::Firmware(_) => Fault::None,
        }
    }
}

/// That a firmware was built for another model, with the text that says it, so that a wrong one can be reported.
#[must_use]
pub fn for_another(what: &str, mark: &Mark, picked: &str) -> String {
    format!(
        "{what} says that it was made for the {}, and you picked the {picked}. It says so with the text {}",
        mark.model, mark.text
    )
}

/// A file whose firmware can go into a slot of this reader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picked {
    /// The firmware in it.
    pub firmware: Released,
    /// Whether it was taken out of a file with more in it: a loader and a table, which are not used.
    pub from_package: bool,
    /// The SHA-256 of the file.
    pub sha256: [u8; 32],
}

/// What the project's list says of a file that is given as this firmware.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compared<'a> {
    /// It is this file of the list, for this model.
    Same(&'a Offered),
    /// The list came, and has no such file for this model.
    Another,
    /// The project has no list that a page can read, so there is nothing to compare with.
    NoList,
    /// The list did not come. It may well have the file.
    NoAnswer,
}

impl Picked {
    /// Looks at a file. `known` is what `profiles/releases.toml` has, and `marks` what `profiles/models.toml` has.
    ///
    /// # Errors
    /// Says why it is not taken.
    pub fn new(
        profile: &Profile,
        revisions: Option<Revisions>,
        known: &[Firmware],
        marks: &[Mark],
        file: &[u8],
    ) -> Result<Self, PickedRefusal> {
        if !may_be_one(profile, file.len() as u64) {
            return Err(PickedRefusal::TooLong);
        }
        if file.starts_with(b"PK\x03\x04") || file.starts_with(&[0x1F, 0x8B]) {
            return Err(PickedRefusal::Archive);
        }
        let (app, from_package) = match package::firmware(file, profile.flash_bytes) {
            Ok(app) => (app, true),
            Err(PackageRefusal::App) => (file, false),
            // What has neither a table nor the start of an image is simply no firmware.
            Err(PackageRefusal::NoTable) => return Err(PickedRefusal::Firmware(AddRefusal::NotAnImage)),
            Err(why) => return Err(PickedRefusal::Package(why)),
        };
        let firmware = Released::new(profile, revisions, app).map_err(PickedRefusal::Firmware)?;
        if let Some(mark) = of_another(firmware.bytes(), marks, &profile.model) {
            return Err(PickedRefusal::ForAnother { mark: mark.clone(), picked: profile.model.clone() });
        }
        if let Some((why, is_that_file)) = not_seen(known, &profile.model, &firmware.sum(), firmware.own()) {
            let (version, way) = (why.version.clone(), why.way.clone());
            return Err(PickedRefusal::NotSeenToWork { is_that_file, version, way });
        }
        Ok(Self { firmware, from_package, sha256: Sha256::digest(file).into() })
    }

    /// What it calls itself, and its version. `rules` is the text of `profiles/firmwares.txt`.
    #[must_use]
    pub fn called(&self, rules: &str) -> (Option<String>, Option<String>) {
        let name = self.firmware.suggested(rules);
        let version =
            names::version(name.as_deref().unwrap_or_default(), self.firmware.own(), self.firmware.bytes(), rules);
        (name, version.filter(|v| crate::install::shown(v)))
    }

    /// How far the firmware in it was tried. `rules` is the text of `profiles/firmwares.txt`.
    #[must_use]
    pub fn tried(&self, rules: &str, known: &[Firmware], model: &str) -> How {
        tried(self.firmware.bytes(), rules, known, model).how
    }

    /// Whether this very file is known to be this firmware, for one whose project gives no list. That is what was tried here, and no
    /// checksum of the project.
    #[must_use]
    pub fn was_tried_as(&self, firmware: &Firmware, model: &str) -> bool {
        let is = |sum| matches!(firmware.known(model, "", sum), Known::ThisFile(_));
        firmware.list.is_none() && (is(&self.sha256) || is(&self.firmware.sum()))
    }
}

/// Whether a file of this length can hold a firmware for this reader, before it is read.
#[must_use]
pub fn may_be_one(profile: &Profile, bytes: u64) -> bool {
    bytes <= u64::from(profile.flash_bytes)
}

/// Compares a file, by its SHA-256, with what the project has for this model. `list` is `None` if it did not come.
#[must_use]
pub fn compare<'a>(firmware: &Firmware, model: &str, list: Option<&'a [Offered]>, sha256: &[u8; 32]) -> Compared<'a> {
    match list {
        _ if firmware.list.is_none() => Compared::NoList,
        None => Compared::NoAnswer,
        Some(list) => firmware.released(model, list, sha256).map_or(Compared::Another, Compared::Same),
    }
}
