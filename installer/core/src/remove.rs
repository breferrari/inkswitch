//! How inkswitch is removed: one firmware stays, and the original loader and table come back.
use std::fmt;

use crate::backup::CheckedBackup;
use crate::check::{inside, layout, loader_kind, START_BYTES, TABLE_AT};
use crate::chip::{FlashRange, CHIPS};
use crate::image::{Content, Image};
use crate::list::{choice, Places};
use crate::names;
use crate::otadata::Otadata;
use crate::profile::Profile;
use crate::record::{self, Record, Sector};
use crate::report::{Layout, Loader, Refusal, Report, Slot};
use crate::restore::beyond_the_table;
use crate::steps::{Part, Piece, Steps, Write};
use crate::table::{self, Checksum};

const SECTOR: u32 = 4096;

/// Why there is no plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemoveRefusal {
    /// `check` found these reasons not to write.
    Reader(Vec<Refusal>),
    /// inkswitch's partition table is not there.
    NoInkswitch,
    /// The originals are not a whole loader and the table that this model is sold with, or they are inkswitch's own.
    Originals,
    /// The slot to keep, 0 or 1, holds no whole firmware.
    NotWhole(u8),
    /// The update in this slot has not said yet that it works.
    OnTrial(u8),
    /// The flash is not as the profile says.
    Profile,
}

impl fmt::Display for RemoveRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let place = |slot: &u8| if *slot == 0 { "first" } else { "second" };
        match self {
            Self::Reader(why) => {
                let why: Vec<String> = why.iter().map(ToString::to_string).collect();
                f.write_str(&why.join(", and "))
            }
            Self::NoInkswitch => f.write_str("inkswitch's partition table is not on this reader"),
            Self::Originals => f.write_str(
                "the originals are not the loader and the table that this reader was sold with. Take the file that ends in \
                 .originals beside the backup from before the install, or that backup itself",
            ),
            Self::NotWhole(slot) => write!(f, "the {} slot holds no whole firmware", place(slot)),
            Self::OnTrial(slot) => write!(
                f,
                "the update in the {} slot has not said yet that it works. Start it once, and run this again with a new \
                 file",
                place(slot)
            ),
            Self::Profile => f.write_str("the flash is not as the profile says"),
        }
    }
}

impl std::error::Error for RemoveRefusal {}

/// A slot with something in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    /// 0 or 1.
    pub slot: u8,
    /// The name that its owner gave it, or its own. `None` if neither can be told.
    pub name: Option<String>,
}

/// What remove would do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Removal {
    /// The firmware that stays. It ends in the first slot.
    pub stays: Held,
    /// What is in the other slot, and goes.
    pub goes: Option<Held>,
    /// Whether the names that the owner gave could be read.
    pub named: bool,
    /// What is written.
    pub steps: Steps,
}

/// Whether a removal may begin on this reader, or go on: then its loader and its table may be in any state.
///
/// # Errors
/// Says why not.
pub fn fits(reader: &Report, goes_on: bool) -> Result<(), RemoveRefusal> {
    let why = if goes_on { beyond_the_table(reader) } else { reader.refusals.clone() };
    if !why.is_empty() {
        return Err(RemoveRefusal::Reader(why));
    }
    if !goes_on && reader.layout != Some(Layout::Installed) {
        return Err(RemoveRefusal::NoInkswitch);
    }
    Ok(())
}

/// The original loader and table, from the file that install saved or from a whole backup, which begins with the same.
///
/// # Errors
/// If they are not what this model is sold with.
pub fn originals<'a>(profile: &Profile, saved: &'a CheckedBackup) -> Result<&'a [u8], RemoveRefusal> {
    let refused = RemoveRefusal::Originals;
    let bytes = saved.part(0, START_BYTES).ok_or(refused.clone())?;
    let (loader, rest) = bytes.split_at_checked(TABLE_AT as usize).ok_or(refused.clone())?;
    let table = table::parse(rest.get(..table::TABLE_BYTES).ok_or(refused.clone())?, profile.flash_bytes);
    let chip = CHIPS.iter().find(|c| c.name == profile.chip).ok_or(refused.clone())?;
    let sound = table.fault.is_none() && table.checksum == Checksum::Right;
    // An unknown loader is an image for this chip whose segments fit its place, and not ours. That its bytes fit its own hash cannot
    // be asked: those of the one reader seen do not, and it starts. That they are what was read, the description says.
    let good = sound
        && saved.chip == profile.chip
        && saved.model == profile.model
        && layout(profile, &table) == Some(Layout::Shipped)
        && matches!(loader_kind(loader, chip, Some(profile)), Loader::Shipped | Loader::Unknown);
    good.then_some(bytes).ok_or(refused)
}

/// Plans a removal. `backup` was made with inkswitch on the reader, `keep` is the slot that stays, 0 or 1, and `rules` is
/// the text of `profiles/firmwares.txt`.
///
/// # Errors
/// Says why nothing may be written.
pub fn plan(
    profile: &Profile,
    backup: &CheckedBackup,
    saved: &CheckedBackup,
    keep: u8,
    rules: &str,
) -> Result<Removal, RemoveRefusal> {
    let refused = RemoveRefusal::Profile;
    let originals = originals(profile, saved)?;
    let inside = inside(std::slice::from_ref(profile), &backup.chip, backup.flash().to_vec());
    fits(&inside, false)?;
    let places = Places::of(profile).ok_or(refused.clone())?;
    let [first, second] = [inside.slots.first(), inside.slots.get(1)];
    let (stays, goes) = if keep == 0 { (first, second) } else { (second, first) };
    let (stays, goes) = stays.zip(goes).ok_or(refused.clone())?;

    let not_whole = RemoveRefusal::NotWhole(keep);
    let Content::Image(image) = &stays.content else { return Err(not_whole) };
    let at = places.slots.get(usize::from(keep)).ok_or(refused.clone())?.offset;
    let kept = backup.part(at, image.length).filter(|b| image.starts(b)).ok_or(not_whole)?;

    let bytes = backup.part(places.otadata.offset, places.otadata.size).ok_or(refused.clone())?;
    let otadata = Otadata::read(bytes).ok_or(refused.clone())?;
    if let Some(slot) = otadata.slot().filter(|_| otadata.on_trial()) {
        return Err(RemoveRefusal::OnTrial(slot));
    }

    let sectors = backup.part(places.record.offset, places.record.size).ok_or(refused.clone())?;
    let record = latest(sectors);
    let held =
        |slot: u8, content: &Slot| Held { slot, name: name(slot, content, record.as_ref(), backup, &places, rules) };
    let removal = (held(keep, stays), (goes.content != Content::None).then(|| held(1 - keep, goes)));
    let named = record.is_some();
    let writes = List { places: &places, otadata, record, writes: Vec::new() }
        .of(keep, kept, originals)
        .ok_or(refused.clone())?;

    let ranges = [
        (0, START_BYTES),
        (places.otadata.offset, places.otadata.size),
        (places.slots[0].offset, places.slots[0].size),
        (places.slots[1].offset, places.slots[1].size),
        (places.menu.offset, places.menu.size),
        (places.record.offset, places.record.size),
    ];
    let compared: Option<Vec<FlashRange>> =
        ranges.iter().map(|(at, size)| FlashRange::new(*at, *size, profile.flash_bytes)).collect();
    let loose = places.record.offset as usize..(places.record.offset + places.record.size) as usize;
    let steps = Steps::new(writes, compared.ok_or(refused.clone())?, loose).ok_or(refused)?;
    Ok(Removal { stays: removal.0, goes: removal.1, named, steps })
}

/// The record that counts, and the sector it is in.
fn latest(sectors: &[u8]) -> Option<(u32, Record)> {
    let read = |(i, bytes): (u32, &[u8])| match record::decode(bytes) {
        Sector::Valid(record) => Some((i, *record)),
        _ => None,
    };
    (0..).zip(sectors.chunks(SECTOR as usize)).filter_map(read).max_by_key(|(_, record)| record.sequence)
}

/// The owner's name counts for the very image it was given to. An update that the menu has not seen yet is another one.
fn name(
    slot: u8,
    content: &Slot,
    record: Option<&(u32, Record)>,
    backup: &CheckedBackup,
    places: &Places,
    rules: &str,
) -> Option<String> {
    let Content::Image(Image { length, sha256, details, .. }) = &content.content else { return None };
    let given = record.and_then(|(_, r)| r.slots.get(usize::from(slot)));
    if let Some(given) = given.filter(|g| Some(g.sha256) == *sha256 && !g.name.is_empty()) {
        return Some(given.name.clone());
    }
    let bytes = backup.part(places.slots.get(usize::from(slot))?.offset, *length)?;
    names::suggest(details.as_ref().map(|d| d.name.as_str()), bytes, rules)
}

struct List<'a> {
    places: &'a Places,
    /// As it is after the writes so far.
    otadata: Otadata,
    /// `None` if there is none that this version reads. Then it is left alone: the loader goes by otadata.
    record: Option<(u32, Record)>,
    writes: Vec<Write>,
}

impl List<'_> {
    /// The order is the point: after each write there is a firmware that starts. plan.md has the reasons.
    fn of(mut self, keep: u8, kept: &[u8], originals: &[u8]) -> Option<Vec<Write>> {
        let [first, second] = &self.places.slots;
        let (first, second) = (first.offset, second.offset);
        if self.otadata.slot() != Some(keep) {
            self.choose(keep)?;
        }
        if keep != 0 {
            let needs = Some(Piece { offset: second, bytes: kept.to_vec() });
            self.writes.push(Write { needs, ..Write::new(Part::Firmware(0), first, kept.to_vec()) });
            if let Some((_, Record { slots: [first, second], .. })) = &mut self.record {
                first.clone_from(second);
            }
            self.choose(0)?;
        }
        // From here to the end only the first slot can start. Neither place of the second one may look like a firmware:
        // the original loader looks at the one, and a later install at the other.
        let needs = Some(Piece { offset: first, bytes: kept.to_vec() });
        let empty = vec![0xFF; SECTOR as usize];
        self.writes.push(Write { needs, ..Write::new(Part::Old, second, empty.clone()) });
        self.writes.push(Write::new(Part::Old, self.places.shipped[1].0, empty));
        // The table first, for the same state in between that an install goes through: our loader with the shipped table,
        // where it starts what otadata names. Nobody saw the shipped loader with our table.
        let (loader, table) = originals.split_at_checked(TABLE_AT as usize)?;
        self.writes.push(Write::new(Part::Table, TABLE_AT, table.to_vec()));
        self.writes.push(Write::new(Part::Loader, 0, loader.to_vec()));
        // One write for both, so that a run that goes on cannot take one of them for all.
        let (menu, record) = (&self.places.menu, &self.places.record);
        let rest =
            (menu.offset + menu.size == record.offset).then(|| vec![0xFF; (menu.size + record.size) as usize])?;
        self.writes.push(Write::new(Part::Rest, menu.offset, rest));
        Some(self.writes)
    }

    fn choose(&mut self, slot: u8) -> Option<()> {
        self.writes.push(choice(self.places, &mut self.otadata, slot)?);
        let Some((sector, record)) = &mut self.record else { return Some(()) };
        *sector = 1 - *sector;
        record.sequence = record.sequence.checked_add(1)?;
        record.chosen = slot;
        record.otadata_seen = self.otadata.seen();
        let offset = self.places.record.offset + *sector * SECTOR;
        self.writes.push(Write::new(Part::Record, offset, record::encode(record)?));
        Some(())
    }
}
