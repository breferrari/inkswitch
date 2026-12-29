//! How a released firmware is put into a slot beside another one.
use std::fmt;
use std::ops::Range;

use crate::backup::CheckedBackup;
use crate::check::{inside, is_menu};
use crate::chip::id_of;
pub use crate::held::Held;
use crate::held::{latest, name, steps, whole, List};
use crate::image::{self, Content};
use crate::install::shown;
use crate::list::Places;
use crate::names;
use crate::otadata::Otadata;
use crate::profile::Profile;
use crate::record::{self, Identity, Record, Sector};
use crate::report::{Inkswitch, Refusal, Report, Slot};
use crate::steps::{Part, Steps, Write};

/// Why there is no plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddRefusal {
    /// `check` found these reasons not to write.
    Reader(Vec<Refusal>),
    /// inkswitch is not there, or not whole.
    NoInkswitch,
    /// The file does not begin with an image.
    NotAnImage,
    /// The image is cut off or damaged.
    Damaged,
    /// The image is for another chip.
    OtherChip,
    /// The image is for other revisions of the chip than the reader's.
    OtherRevision,
    /// The revision of the reader's chip cannot be read.
    UnknownRevision,
    /// The image is no app, such as a loader. A file for a whole flash begins with one.
    NoApp,
    /// The image is inkswitch's own menu.
    Menu,
    /// Something is behind the image in its file.
    MoreBehind,
    /// The image is longer than a slot.
    TooLong {
        /// Its length.
        bytes: usize,
        /// What a slot holds.
        room: u32,
    },
    /// A name has 1 to 32 characters of plain ASCII, or the menu cannot show it.
    Name(String),
    /// The other firmware has this name already.
    SameName,
    /// The other slot, 0 or 1, holds no whole firmware. Then nothing would start while this one is written.
    OtherNotWhole(u8),
    /// The update in this slot has not said yet that it works.
    OnTrial(u8),
    /// The same, and the slot holds no whole firmware, so it never will.
    DamagedOnTrial(u8),
    /// A later version of inkswitch wrote the record.
    RecordLater,
    /// The flash is not as the profile says.
    Profile,
}

impl fmt::Display for AddRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let place = |slot: &u8| if *slot == 0 { "first" } else { "second" };
        match self {
            Self::Reader(why) => {
                let why: Vec<String> = why.iter().map(ToString::to_string).collect();
                f.write_str(&why.join(", and "))
            }
            Self::NoInkswitch => f.write_str("inkswitch is not whole on this reader. Install it first"),
            Self::NotAnImage => f.write_str("the file is no firmware image"),
            Self::Damaged => f.write_str("the image is damaged or cut off. Download it again"),
            Self::OtherChip => f.write_str("the image is for another chip"),
            Self::OtherRevision => f.write_str("the image is for another revision of the chip than this reader has"),
            Self::UnknownRevision => f.write_str("the revision of this reader's chip cannot be read"),
            Self::NoApp => f.write_str(
                "the image is not that of an app. A file for the whole flash is not either: take the project's file for \
                 an update",
            ),
            Self::Menu => f.write_str("the image is inkswitch's own menu"),
            Self::MoreBehind => f.write_str(
                "there is more in the file than one image. Take the project's file for an update, without a signature",
            ),
            Self::TooLong { bytes, room } => write!(f, "the image has {bytes} bytes, and a slot holds {room}"),
            Self::Name(name) => write!(f, "{name:?} is no name that the menu can show: 1 to 32 plain characters"),
            Self::SameName => f.write_str("the other firmware has this name already. Choose another with --name"),
            Self::OtherNotWhole(slot) => write!(
                f,
                "the {} slot holds no whole firmware, and nothing else would start while this one is written",
                place(slot)
            ),
            Self::OnTrial(slot) => write!(
                f,
                "the update in the {} slot has not said yet that it works. Start it once, and run this again with a new \
                 name for the backup",
                place(slot)
            ),
            Self::DamagedOnTrial(slot) => write!(
                f,
                "the last update went into the {} slot, and is not whole there. Press Reset, choose the other firmware \
                 in the boot menu, and run this again with a new name for the backup",
                place(slot)
            ),
            Self::RecordLater => f.write_str("a later version of inkswitch wrote its record on this reader"),
            Self::Profile => f.write_str("the flash is not as the profile says"),
        }
    }
}

impl std::error::Error for AddRefusal {}

/// An image that can go into a slot of this model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Released {
    bytes: Vec<u8>,
    sha256: Option<[u8; 32]>,
    /// The project's name in its app description.
    own_name: String,
}

impl Released {
    /// `file` is what the project released, and `revision` the reader's as its chip gives it, such as `v0.2`.
    ///
    /// # Errors
    /// Says why it may not be written.
    pub fn new(profile: &Profile, revision: &str, file: &[u8]) -> Result<Self, AddRefusal> {
        let room = Places::of(profile).ok_or(AddRefusal::Profile)?.slots.iter().map(|s| s.size).min().unwrap_or(0);
        let size = u32::try_from(file.len()).map_err(|_| AddRefusal::TooLong { bytes: file.len(), room })?;
        // Nothing is read behind `size`: an image that does not end inside its file is broken.
        let read = |at: u32, n: u32| {
            let bytes = file.get(at as usize..).and_then(|b| b.get(..n as usize));
            bytes.map(<[u8]>::to_vec).ok_or(AddRefusal::Damaged)
        };
        let image = match image::read(size, read)? {
            Content::Image(image) => image,
            Content::Broken => return Err(AddRefusal::Damaged),
            Content::None => return Err(AddRefusal::NotAnImage),
        };
        let chip = id_of(&profile.chip).ok_or(AddRefusal::Profile)?;
        if image.chip != chip {
            return Err(AddRefusal::OtherChip);
        }
        let (bytes, behind) = file.split_at_checked(image.length as usize).ok_or(AddRefusal::Damaged)?;
        if !image.starts(bytes, Some(chip)) {
            return Err(AddRefusal::Damaged);
        }
        let Some(details) = &image.details else { return Err(AddRefusal::NoApp) };
        if is_menu(&image) {
            return Err(AddRefusal::Menu);
        }
        // Some tools fill a file up. An erased flash looks the same.
        if behind.iter().any(|b| *b != 0xFF) {
            return Err(AddRefusal::MoreBehind);
        }
        if image.length > room {
            return Err(AddRefusal::TooLong { bytes: image.length as usize, room });
        }
        let is = number(revision).ok_or(AddRefusal::UnknownRevision)?;
        let [lowest, highest] = image.revisions;
        if lowest.is_some_and(|l| is < l) || highest.is_some_and(|h| is > h) {
            return Err(AddRefusal::OtherRevision);
        }
        Ok(Self { bytes: bytes.to_vec(), sha256: image.sha256, own_name: details.name.clone() })
    }

    /// Whether the image carries a hash. Without one only a checksum of one byte says whether it was damaged on its way.
    #[must_use]
    pub fn has_hash(&self) -> bool {
        self.sha256.is_some()
    }

    /// A name to suggest. `rules` is the text of `profiles/firmwares.txt`.
    #[must_use]
    pub fn suggested(&self, rules: &str) -> Option<String> {
        names::suggest(Some(&self.own_name), &self.bytes, rules).filter(|n| shown(n))
    }
}

/// `v1.2` as ESP-IDF counts it: 102.
pub(crate) fn number(revision: &str) -> Option<u16> {
    let (major, minor) = revision.strip_prefix('v')?.split_once('.')?;
    major.parse::<u16>().ok()?.checked_mul(100)?.checked_add(minor.parse().ok()?)
}

/// Whether the menu can show this name.
///
/// # Errors
/// Says what a name has to be.
pub fn check_name(name: &str) -> Result<(), AddRefusal> {
    if shown(name) {
        Ok(())
    } else {
        Err(AddRefusal::Name(name.to_owned()))
    }
}

/// What add would do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Addition {
    /// The slot that the new firmware goes into, 0 or 1.
    pub slot: u8,
    /// The firmware in the other slot. It stays, and it is the one that starts until the owner chooses another.
    pub stays: Held,
    /// What is in the slot now, and goes.
    pub goes: Option<Held>,
    /// Whether what goes is a whole firmware. If not, a loader does not start it.
    pub goes_whole: bool,
    /// The slot that was chosen before. With `None` the loader opened the boot menu at each start.
    pub chosen: Option<u8>,
    /// Whether the names that the owner gave could be read.
    pub named: bool,
    /// What is written.
    pub steps: Steps,
    /// Where the slot is in the flash.
    room: Range<usize>,
}

impl Addition {
    /// A firmware in the slot that goes and that no backup has: a run before put another file there, and was cut after
    /// it. `reader` is what the reader holds now, `rules` the text of `profiles/firmwares.txt`.
    ///
    /// Without a hash a piece of an image passes for a whole one if its checksum of one byte fits by chance. Then only a
    /// piece of this very file is left out.
    #[must_use]
    pub fn unsaved(&self, backup: &CheckedBackup, released: &Released, reader: &[u8], rules: &str) -> Option<Held> {
        let now = reader.get(self.room.clone())?;
        let read = |at: u32, n: u32| now.get(at as usize..)?.get(..n as usize).map(<[u8]>::to_vec);
        let Ok(Content::Image(image)) = image::read(u32::try_from(now.len()).ok()?, |at, n| read(at, n).ok_or(()))
        else {
            return None;
        };
        let bytes = now.get(..image.length as usize).filter(|b| image.starts(b, id_of(&backup.chip)))?;
        let same_start = |other: &[u8]| bytes.iter().zip(other).take(4096).all(|(a, b)| a == b);
        let known = backup.flash().get(self.room.clone()).is_some_and(|b| b.starts_with(bytes))
            || released.bytes == bytes
            || (image.sha256.is_none() && same_start(&released.bytes));
        let own_name = image.details.as_ref().map(|d| d.name.as_str());
        (!known).then(|| Held { slot: self.slot, name: names::suggest(own_name, bytes, rules) })
    }
}

/// Whether a firmware may be added on this reader. A cut of add leaves the loader and the table whole, so this holds for
/// a run that goes on too.
///
/// # Errors
/// Says why not.
pub fn fits(reader: &Report) -> Result<(), AddRefusal> {
    if !reader.refusals.is_empty() {
        return Err(AddRefusal::Reader(reader.refusals.clone()));
    }
    if reader.inkswitch != Some(Inkswitch::Whole) {
        return Err(AddRefusal::NoInkswitch);
    }
    Ok(())
}

/// Plans an addition. `slot` is where it goes, 0 or 1. `None` takes the one that is not chosen, or the one without a whole
/// firmware if only one has none. `rules` is the text
/// of `profiles/firmwares.txt`.
///
/// # Errors
/// Says why nothing may be written.
pub fn plan(
    profile: &Profile,
    backup: &CheckedBackup,
    released: &Released,
    given: &str,
    slot: Option<u8>,
    rules: &str,
) -> Result<Addition, AddRefusal> {
    let refused = AddRefusal::Profile;
    let inside = inside(std::slice::from_ref(profile), &backup.chip, backup.flash().to_vec());
    fits(&inside)?;
    check_name(given)?;
    let places = Places::of(profile).ok_or(refused.clone())?;

    let bytes = backup.part(places.otadata.offset, places.otadata.size).ok_or(refused.clone())?;
    let otadata = Otadata::read(bytes).ok_or(refused.clone())?;
    let content = |slot: u8| inside.slots.get(usize::from(slot));
    let wholes = [0, 1].map(|slot| whole(backup, &places, &content(slot)?.content, slot));
    let is_whole = |slot: &u8| wholes[usize::from(*slot)].is_some();
    if let Some(slot) = otadata.slot().filter(|_| otadata.on_trial()) {
        // Without another whole firmware there is none to choose in the menu.
        return Err(match (is_whole(&slot), is_whole(&(1 - slot))) {
            (true, _) => AddRefusal::OnTrial(slot),
            (false, true) => AddRefusal::DamagedOnTrial(slot),
            (false, false) => AddRefusal::OtherNotWhole(1 - slot),
        });
    }
    // The chosen firmware stays, if it is whole. Else the first one that is: the menu marks the first slot, too.
    let keep = otadata.slot().filter(is_whole).unwrap_or(u8::from(!is_whole(&0)));
    let slot = slot.unwrap_or(1 - keep);
    let other = 1u8.checked_sub(slot).ok_or(refused.clone())?;
    let goes_whole = is_whole(&slot);
    let [first, second] = wholes;
    let other_piece = if other == 0 { first } else { second }.ok_or(AddRefusal::OtherNotWhole(other))?;

    let sectors = backup.part(places.record.offset, places.record.size).ok_or(refused.clone())?;
    if sectors.chunks(4096).any(|s| record::decode(s) == Sector::Later) {
        return Err(AddRefusal::RecordLater);
    }
    let known = latest(sectors);
    let held = |slot: u8| {
        let content = content(slot)?;
        let name = name(slot, content, known.as_ref(), backup, &places, rules);
        (content.content != Content::None).then_some(Held { slot, name })
    };
    let (stays, goes) = (held(other).ok_or(refused.clone())?, held(slot));
    if stays.name.as_deref() == Some(given) {
        return Err(AddRefusal::SameName);
    }
    let named = known.is_some();

    // Both slots get what the owner wants in them, so no firmware is missing any more.
    let (sector, mut record) = known.unwrap_or((1, blank(&stays, content(other))?));
    record.layout_changed = false;
    record.displaced.clear();
    let mut list = List { places: &places, otadata, record: Some((sector, record)), writes: Vec::new() };
    let chosen = list.otadata.slot();
    if chosen != Some(other) {
        list.choose(other).ok_or(refused.clone())?;
    }
    let place = places.slots.get(usize::from(slot)).ok_or(refused.clone())?;
    let (offset, room) = (place.offset, place.offset as usize..(place.offset + place.size) as usize);
    // From here on nothing but the other firmware starts, until this one is whole.
    let write = Write::new(Part::Firmware(slot), offset, released.bytes.clone());
    list.writes.push(Write { needs: Some(other_piece), ..write });
    if let Some((_, record)) = &mut list.record {
        record.chosen = other;
        let sha256 = released.sha256.unwrap_or_default();
        // The menu app finds the version by itself, with the rules in profiles/firmwares.txt.
        let is = Identity { name: given.to_owned(), version: String::new(), sha256 };
        *record.slots.get_mut(usize::from(slot)).ok_or(refused.clone())? = is;
    }
    list.note_alone().ok_or(refused.clone())?;

    let ranges = [&places.otadata, &places.slots[0], &places.slots[1], &places.record].map(|p| (p.offset, p.size));
    let steps = steps(list.writes, &ranges, &places.record, profile.flash_bytes).ok_or(refused)?;
    Ok(Addition { slot, stays, goes, goes_whole, chosen, named, steps, room })
}

/// A record for a reader whose own one cannot be read. It knows the firmware that stays, by the name that it has itself.
fn blank(stays: &Held, content: Option<&Slot>) -> Result<Record, AddRefusal> {
    let sha256 = content.and_then(|s| if let Content::Image(image) = &s.content { image.sha256 } else { None });
    let mut slots = [Identity::default(), Identity::default()];
    let name = stays.name.clone().filter(|n| shown(n)).unwrap_or_default();
    *slots.get_mut(usize::from(stays.slot)).ok_or(AddRefusal::Profile)? =
        Identity { name, version: String::new(), sha256: sha256.unwrap_or_default() };
    Ok(Record {
        sequence: 0,
        chosen: stays.slot,
        layout_changed: false,
        otadata_seen: [u32::MAX; 2],
        slots,
        displaced: String::new(),
    })
}
