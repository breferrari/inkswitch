//! What the slots of a reader hold now, if a set-up may begin from it.
use sha2::{Digest, Sha256};

use super::SetupRefusal;
use crate::add::{self, AddRefusal};
use crate::backup::CheckedBackup;
use crate::check::inside;
use crate::held::{self, latest};
use crate::image::Content;
use crate::install::{self, InstallRefusal};
use crate::list::Places;
use crate::names;
use crate::otadata::Otadata;
use crate::profile::Profile;
use crate::record::{self, Sector};
use crate::releases::{self, Firmware as Known, NotSeen};
use crate::report::Report;

/// A slot as it is.
pub(super) struct Now {
    pub(super) name: Option<String>,
    pub(super) bytes: Vec<u8>,
    /// The hash that the image carries.
    pub(super) carried: [u8; 32],
    /// What the image says of itself: the project's name, and the version.
    pub(super) own: Option<(String, String)>,
    pub(super) undone: bool,
}

impl Now {
    fn of(bytes: &[u8], content: &Content, name: Option<String>, undone: bool) -> Self {
        let image = if let Content::Image(image) = content { Some(image) } else { None };
        let own = image.and_then(|i| i.details.as_ref()).map(|d| (d.name.clone(), d.version.clone()));
        let carried = image.and_then(|i| i.sha256).unwrap_or_default();
        Self { name, bytes: bytes.to_vec(), carried, own, undone }
    }

    pub(super) fn sum(&self) -> [u8; 32] {
        Sha256::digest(&self.bytes).into()
    }

    pub(super) fn not_seen<'a>(&self, model: &str, known: &'a [Known]) -> Option<(&'a NotSeen, bool)> {
        let own = self.own.as_ref().map(|(name, version)| (name.as_str(), version.as_str()));
        releases::not_seen(known, model, &self.sum(), own)
    }
}

/// What the reader has now, if a set-up may begin from it.
pub(super) struct There {
    pub(super) now: [Option<Now>; 2],
    pub(super) broken: Vec<u8>,
    pub(super) record: Option<(u32, record::Record)>,
}

/// On a reader without inkswitch.
pub(super) fn sold(
    profile: &Profile,
    reader: &Report,
    backup: &CheckedBackup,
    rules: &str,
) -> Result<There, SetupRefusal> {
    let (_, firmwares, broken) = install::look(profile, reader, backup)?;
    let otadata = Places::of(profile).and_then(|p| Otadata::read(backup.part(p.otadata.offset, p.otadata.size)?));
    let otadata = otadata.ok_or(InstallRefusal::Profile)?;
    let now = [0u8, 1].map(|slot| {
        let f = firmwares.iter().find(|f| f.from == slot)?;
        let name = names::suggest(f.name.as_deref(), f.bytes, rules);
        let own = f.name.clone().zip(f.version.clone());
        Some(Now { name, bytes: f.bytes.to_vec(), carried: f.sha256, own, undone: otadata.undone(slot).is_some() })
    });
    Ok(There { now, broken, record: None })
}

/// Where inkswitch is there.
pub(super) fn with_inkswitch(
    profile: &Profile,
    reader: &Report,
    backup: &CheckedBackup,
    places: &Places,
    rules: &str,
) -> Result<There, SetupRefusal> {
    let refused = InstallRefusal::Profile;
    let inside = inside(std::slice::from_ref(profile), &backup.chip, backup.flash().to_vec());
    add::fits(reader, false)?;
    add::fits(&inside, false)?;
    if reader.model.as_ref() != Some(&profile.model) || backup.model != profile.model {
        return Err(InstallRefusal::OtherModel.into());
    }
    let sectors = backup.part(places.record.offset, places.record.size).ok_or(refused.clone())?;
    if sectors.chunks(4096).any(|s| record::decode(s) == Sector::Later) {
        return Err(AddRefusal::RecordLater.into());
    }
    let record = latest(sectors);
    let bytes = backup.part(places.otadata.offset, places.otadata.size).ok_or(refused.clone())?;
    let otadata = Otadata::read(bytes).ok_or(refused)?;
    let mut broken = Vec::new();
    let mut now = [None, None];
    for ((slot, content), now) in (0u8..).zip(&inside.slots).zip(now.iter_mut()) {
        let Some(whole) = held::whole(backup, places, &content.content, slot) else {
            if content.content != Content::None {
                broken.push(slot);
            }
            continue;
        };
        let name = held::name(slot, content, record.as_ref(), backup, places, rules);
        // One that the record knows may be of the firmware before the one that is there now.
        let told = |sequence: u32| record.as_ref().is_some_and(|(_, r)| r.otadata_seen.contains(&sequence));
        let undone = otadata.undone(slot).is_some_and(|sequence| !told(sequence));
        *now = Some(Now::of(&whole.bytes, &content.content, name, undone));
    }
    Ok(There { now, broken, record })
}
