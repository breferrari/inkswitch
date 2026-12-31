//! Holds what the projects released: which versions there are, which one the owner gave, and which was made for another model.

use inkswitch_core::picked::{compare, Compared};
use inkswitch_core::releases::{Channel, Firmware, Offered, Source};
use wasm_bindgen::prelude::wasm_bindgen;

use crate::data;
use crate::file::File;

/// The lists of releases, as the page got them. For one picked model.
#[wasm_bindgen]
pub struct Lists {
    model: String,
    /// Each firmware for this model, and its list once that came.
    all: Vec<(Firmware, Option<Vec<Offered>>)>,
}

/// One version of a firmware that an owner can choose.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug, Clone, PartialEq)]
pub struct Offer {
    /// The name of the firmware, as the boot menu will call it.
    pub firmware: String,
    /// The firmware under which it is offered: for a build of the night that of its release, and else its own.
    pub under: String,
    /// What that firmware is, in a few words.
    pub about: Option<String>,
    /// Whether nobody tried this version with inkswitch.
    pub is_untried: bool,
    /// Which one it is: `current`, `previous` or `nightly`.
    pub which: String,
    /// Its version, as the project calls the release. `None` if no list says it.
    pub version: Option<String>,
    /// Its length.
    pub size: Option<f64>,
    /// Where the file is. `None` without a list, or if its name is not a plain one.
    pub address: Option<String>,
    sha256: Option<[u8; 32]>,
}

#[wasm_bindgen]
impl Offer {
    /// Whether this is the file with this SHA-256.
    #[must_use]
    pub fn is(&self, sha256: &[u8]) -> bool {
        self.sha256.is_some_and(|sum| sum == sha256)
    }
}

/// What a file is by its checksum.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Whose {
    /// The name of the firmware.
    pub firmware: String,
    /// The version that the project's list gives it.
    pub version: Option<String>,
}

#[wasm_bindgen]
impl Lists {
    /// Without a file yet.
    ///
    /// # Errors
    /// If the data does not fit. A test holds that it does.
    #[wasm_bindgen(constructor)]
    pub fn new(brand: &str, name: &str) -> Result<Lists, String> {
        let model = format!("{brand} {name}");
        let is_for = |firmware: &Firmware| firmware.files.iter().any(|(of, _)| *of == model);
        let all = data::firmwares()?.into_iter().filter(is_for).map(|f| (f, None)).collect();
        Ok(Self { model, all })
    }

    /// The repositories whose releases to ask GitHub for: those whose list did not come yet.
    #[must_use]
    pub fn wanted(&self) -> Vec<String> {
        self.all.iter().filter(|(_, files)| files.is_none()).filter_map(|(firmware, _)| firmware.list.clone()).collect()
    }

    /// Says that the list of this repository came. Its files follow, if there are any.
    pub fn came(&mut self, repository: &str) {
        for (_, files) in self.all.iter_mut().filter(|(firmware, _)| firmware.list.as_deref() == Some(repository)) {
            files.get_or_insert_default();
        }
    }

    /// Takes one file of a release. `digest` is GitHub's, such as `sha256:` and 64 digits. A file without one tells nothing
    /// and is left out.
    pub fn add(&mut self, repository: &str, release: &str, name: &str, size: f64, digest: &str) {
        let of = self.all.iter_mut().find(|(firmware, _)| firmware.list.as_deref() == Some(repository));
        let sum = digest.strip_prefix("sha256:").and_then(sum);
        // A size is a whole number and far below what a float holds.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        if let (Some((_, Some(files))), Some(sha256), true) = (of, sum, size >= 0.0 && size.fract() == 0.0) {
            files.push(Offered { release: release.to_owned(), name: name.to_owned(), size: size as u64, sha256 });
        }
    }

    /// The name of the file with this SHA-256, if it was released for another model than the picked one.
    #[must_use]
    pub fn for_another(&self, sha256: &[u8]) -> Option<String> {
        let sum = sha256.try_into().ok()?;
        let of = |(firmware, files): &(Firmware, Option<Vec<Offered>>)| {
            Some(firmware.for_another(&self.model, files.as_ref()?, &sum)?.name.clone())
        };
        self.all.iter().find_map(of)
    }

    /// The names of the firmwares that there are for this model, in the order of the data.
    #[must_use]
    pub fn names(&self) -> Vec<String> {
        self.all.iter().map(|(firmware, _)| firmware.name.clone()).collect()
    }

    /// What there is of each firmware, in the order of the data: the current version, the one before it, and the build of the night.
    /// Without its list there is the current one alone, and no version is said.
    #[must_use]
    pub fn offers(&self) -> Vec<Offer> {
        self.all.iter().flat_map(|(firmware, files)| self.versions(firmware, files.as_deref())).collect()
    }

    /// Whether the project of this firmware has a list that a page can read.
    #[must_use]
    pub fn has_list(&self, name: &str) -> bool {
        self.of(name).is_some_and(|(firmware, _)| firmware.list.is_some())
    }

    /// The page of its project where an owner finds it.
    #[must_use]
    pub fn page(&self, name: &str) -> Option<String> {
        let (firmware, _) = self.of(name)?;
        let link = |(of, source): &(String, Source)| match source {
            Source::Link(link) if *of == self.model => Some(link.clone()),
            _ => None,
        };
        let list = firmware.list.as_ref().map(|list| format!("https://github.com/{list}/releases"));
        firmware.files.iter().find_map(link).or(list)
    }

    /// The firmware that this file is. `None` if no list has it, and for one without a list if it was never tried here.
    #[must_use]
    pub fn whose(&self, file: &File) -> Option<Whose> {
        let picked = file.picked.as_ref()?;
        self.all.iter().find_map(|(firmware, files)| {
            let version = match compare(firmware, &self.model, files.as_deref(), &picked.sha256) {
                Compared::Same(offered) => Some(offered.version().to_owned()),
                _ if picked.was_tried_as(firmware, &self.model) => None,
                _ => return None,
            };
            Some(Whose { firmware: firmware.name.clone(), version })
        })
    }

    /// Whether the file calls itself by the name of a known firmware that is not this one.
    #[must_use]
    pub fn is_another(&self, name: &str, file: &File) -> bool {
        let is_not_this = |own: &&String| self.of(name).is_some_and(|(firmware, _)| !firmware.may_call_itself(own));
        file.name.as_ref().filter(is_not_this).is_some_and(|own| self.of(own).is_some())
    }

    /// What the project's list says of a file that is given as this firmware: `same`, `another`, `no-list` or `no-answer`.
    #[must_use]
    pub fn compare(&self, name: &str, file: &File) -> Option<String> {
        let ((firmware, files), picked) = (self.of(name)?, file.picked.as_ref()?);
        let said = match compare(firmware, &self.model, files.as_deref(), &picked.sha256) {
            Compared::Same(_) => "same",
            Compared::Another => "another",
            Compared::NoList => "no-list",
            Compared::NoAnswer => "no-answer",
        };
        Some(said.to_owned())
    }
}

impl Lists {
    fn versions(&self, firmware: &Firmware, files: Option<&[Offered]>) -> Vec<Offer> {
        let nightly = firmware.channel == Channel::Nightly;
        let release = if nightly { firmware.release_in(self.all.iter().map(|(of, _)| of)) } else { None };
        let one = |which: &str, file: Option<&Offered>| Offer {
            firmware: firmware.name.clone(),
            under: release.unwrap_or(firmware).name.clone(),
            about: release.unwrap_or(firmware).about.clone(),
            is_untried: firmware.is_untried(&self.model, file.map(Offered::version), file.map(|file| &file.sha256)),
            which: which.to_owned(),
            version: file.map(|file| file.version().to_owned()),
            // Far below what a float holds as a whole number.
            #[allow(clippy::cast_precision_loss)]
            size: file.map(|file| file.size as f64),
            address: file.zip(firmware.list.as_deref()).and_then(|(file, list)| file.address(list)),
            sha256: file.map(|file| file.sha256),
        };
        let found = files.map(|files| firmware.by_version(&self.model, files)).unwrap_or_default();
        let current = one(if nightly { "nightly" } else { "current" }, found.first().copied());
        let before = found.get(1).filter(|_| !nightly); // the card of the release has one previous version
        std::iter::once(current).chain(before.map(|file| one("previous", Some(file)))).collect()
    }

    fn of(&self, name: &str) -> Option<&(Firmware, Option<Vec<Offered>>)> {
        self.all.iter().find(|(firmware, _)| firmware.name == name)
    }
}

fn sum(text: &str) -> Option<[u8; 32]> {
    let mut out = [0; 32];
    let digits = text.len() == 64 && text.bytes().all(|b| b.is_ascii_hexdigit());
    for (i, byte) in out.iter_mut().enumerate().filter(|_| digits) {
        *byte = u8::from_str_radix(text.get(2 * i..2 * i + 2)?, 16).ok()?;
    }
    digits.then_some(out)
}
