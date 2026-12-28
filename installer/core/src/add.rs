//! How a released firmware is put into a slot beside another one.
use std::fmt;

use crate::backup::CheckedBackup;
use crate::check::{inside, is_menu};
use crate::chip::{FlashRange, CHIPS};
pub use crate::held::Held;
use crate::held::{latest, name, List};
use crate::image::{self, Content};
use crate::install::shown;
use crate::list::Places;
use crate::names;
use crate::otadata::Otadata;
use crate::profile::Profile;
use crate::record::{self, Identity, Record, Sector};
use crate::report::{Inkswitch, Refusal, Report};
use crate::steps::{Part, Piece, Steps, Write};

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
    /// The image is no app, such as a loader. A file for a whole flash begins with one.
    NoApp,
    /// The image is inkswitch's own menu.
    Menu,
    /// Something is behind the image in its file.
    MoreBehind,
    /// The image is longer than a slot.
    TooLong,
    /// A name has 1 to 32 characters of plain ASCII, or the menu cannot show it.
    Name(String),
    /// The other firmware has this name already.
    SameName,
    /// The other slot, 0 or 1, holds no whole firmware. Then nothing would start while this one is written.
    OtherNotWhole(u8),
    /// The update in this slot has not said yet that it works.
    OnTrial(u8),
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
            Self::NoApp => f.write_str(
                "the image is not that of an app. A file for the whole flash is not either: take the project's file for \
                 an update",
            ),
            Self::Menu => f.write_str("the image is inkswitch's own menu"),
            Self::MoreBehind => f.write_str(
                "there is more in the file than one image. Take the project's file for an update, without a signature",
            ),
            Self::TooLong => f.write_str("the image is longer than a slot"),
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
                 file",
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
        // Reads zeros behind the end: then its length says that it was cut.
        let read = |at: u32, n: u32| {
            let mut bytes = file.get(at as usize..).unwrap_or_default().to_vec();
            bytes.resize(n as usize, 0);
            Ok::<_, ()>(bytes)
        };
        let size = u32::try_from(file.len()).map_err(|_| AddRefusal::TooLong)?;
        let image = match image::read(u32::MAX / 2, |at, n| {
            read(at, n).map(|b| b.get(..n as usize).map_or(b.clone(), <[u8]>::to_vec))
        }) {
            Ok(Content::Image(image)) => image,
            Ok(Content::Broken) => return Err(AddRefusal::Damaged),
            _ => return Err(AddRefusal::NotAnImage),
        };
        let chip = CHIPS.iter().find(|c| c.name == profile.chip).ok_or(AddRefusal::Profile)?;
        if image.chip != chip.id {
            return Err(AddRefusal::OtherChip);
        }
        if image.length > size {
            return Err(AddRefusal::Damaged);
        }
        let (bytes, behind) = file.split_at_checked(image.length as usize).ok_or(AddRefusal::Damaged)?;
        if !image.starts(bytes) {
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
            return Err(AddRefusal::TooLong);
        }
        let is = number(revision).ok_or(AddRefusal::OtherRevision)?;
        let [lowest, highest] = image.revisions;
        if lowest.is_some_and(|l| is < l) || highest.is_some_and(|h| is > h) {
            return Err(AddRefusal::OtherRevision);
        }
        Ok(Self { bytes: bytes.to_vec(), sha256: image.sha256, own_name: details.name.clone() })
    }

    /// Whether the image carries a hash. Without one nobody can tell whether it was damaged on its way.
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
fn number(revision: &str) -> Option<u16> {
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
    /// Whether what starts changes: the slot to write was the chosen one.
    pub unchosen: bool,
    /// Whether the names that the owner gave could be read.
    pub named: bool,
    /// What is written.
    pub steps: Steps,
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

/// Plans an addition. `slot` is where it goes, 0 or 1, and `None` takes the one that is not chosen. `rules` is the text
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
    if let Some(slot) = otadata.slot().filter(|_| otadata.on_trial()) {
        return Err(AddRefusal::OnTrial(slot));
    }
    let place = |slot: u8| places.slots.get(usize::from(slot));
    let whole = |slot: u8| {
        let Content::Image(image) = &inside.slots.get(usize::from(slot))?.content else { return None };
        let offset = place(slot)?.offset;
        let bytes = backup.part(offset, image.length).filter(|b| image.starts(b))?;
        Some((Piece { offset, bytes: bytes.to_vec() }, image.sha256))
    };
    // With no entry that counts, ESP-IDF starts the first slot that it can.
    let starts = otadata.slot().unwrap_or(u8::from(whole(0).is_none()));
    let slot = slot.unwrap_or(1 - starts);
    let other = 1u8.checked_sub(slot).ok_or(refused.clone())?;
    let (other_piece, other_sha256) = whole(other).ok_or(AddRefusal::OtherNotWhole(other))?;

    let sectors = backup.part(places.record.offset, places.record.size).ok_or(refused.clone())?;
    if sectors.chunks(4096).any(|s| record::decode(s) == Sector::Later) {
        return Err(AddRefusal::RecordLater);
    }
    let known = latest(sectors);
    let held = |slot: u8| {
        let content = inside.slots.get(usize::from(slot))?;
        let name = name(slot, content, known.as_ref(), backup, &places, rules);
        (content.content != Content::None).then_some(Held { slot, name })
    };
    let (stays, goes) = (held(other).ok_or(refused.clone())?, held(slot));
    if stays.name.as_deref() == Some(given) {
        return Err(AddRefusal::SameName);
    }
    let named = known.is_some();

    // Both slots get what the owner wants in them, so no firmware is missing any more.
    let (sector, mut record) = known.unwrap_or((1, blank(&stays, other_sha256)?));
    record.layout_changed = false;
    record.displaced.clear();
    let mut list = List { places: &places, otadata, record: Some((sector, record)), writes: Vec::new() };
    let unchosen = list.otadata.slot() != Some(other);
    if unchosen {
        list.choose(other).ok_or(refused.clone())?;
    }
    let offset = place(slot).ok_or(refused.clone())?.offset;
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
    list.note().ok_or(refused.clone())?;

    let ranges = [&places.otadata, &places.slots[0], &places.slots[1], &places.record];
    let compared: Option<Vec<FlashRange>> =
        ranges.iter().map(|p| FlashRange::new(p.offset, p.size, profile.flash_bytes)).collect();
    let loose = places.record.offset as usize..(places.record.offset + places.record.size) as usize;
    let steps = Steps::new(list.writes, compared.ok_or(refused.clone())?, loose).ok_or(refused)?;
    Ok(Addition { slot, stays, goes, unchosen, named, steps })
}

/// A record for a reader whose own one cannot be read. It knows the firmware that stays, by the name that it has itself.
fn blank(stays: &Held, sha256: Option<[u8; 32]>) -> Result<Record, AddRefusal> {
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
