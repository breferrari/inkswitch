//! What the slots hold once inkswitch is there, and the writes that change what starts.
use crate::backup::CheckedBackup;
use crate::chip::{id_of, FlashRange};
use crate::image::{self, Content, Image};
use crate::list::{choice, Places};
use crate::names;
use crate::otadata::Otadata;
use crate::record::{self, Record, Sector};
use crate::report::Slot;
use crate::steps::{Part, Piece, Steps, Write};
use crate::table::Partition;

const SECTOR: u32 = 4096;

/// A slot with something in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    /// 0 or 1.
    pub slot: u8,
    /// The name that its owner gave it, or its own. `None` if neither can be told.
    pub name: Option<String>,
}

/// The record that counts, and the sector it is in.
pub(crate) fn latest(sectors: &[u8]) -> Option<(u32, Record)> {
    let read = |(i, bytes): (u32, &[u8])| match record::decode(bytes) {
        Sector::Valid(record) => Some((i, *record)),
        _ => None,
    };
    (0..).zip(sectors.chunks(SECTOR as usize)).filter_map(read).max_by_key(|(_, record)| record.sequence)
}

/// The owner's name counts for the very image it was given to. An update that the menu has not seen yet is another one.
pub(crate) fn name(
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

/// The firmware in a slot, if a loader would start it.
pub(crate) fn whole(backup: &CheckedBackup, places: &Places, content: &Content, slot: u8) -> Option<Piece> {
    let Content::Image(image) = content else { return None };
    let offset = places.slots.get(usize::from(slot))?.offset;
    let bytes = backup.part(offset, image.length).filter(|b| image.starts(b, id_of(&backup.chip)))?;
    Some(Piece { offset, bytes: bytes.to_vec() })
}

/// The firmware at the start of `now`, if it is whole and none of those that are known. `saved` are in a backup, and `written`
/// may have been written by a run that was cut.
///
/// Without a hash a piece of an image passes for a whole one if its checksum of one byte fits by chance. Then a piece of one
/// that was being written is left out.
pub(crate) fn unsaved(
    slot: u8,
    now: &[u8],
    chip: &str,
    saved: &[&[u8]],
    written: &[&[u8]],
    rules: &str,
) -> Option<Held> {
    let read = |at: u32, n: u32| now.get(at as usize..)?.get(..n as usize).map(<[u8]>::to_vec);
    let Ok(Content::Image(image)) = image::read(u32::try_from(now.len()).ok()?, |at, n| read(at, n).ok_or(())) else {
        return None;
    };
    let bytes = now.get(..image.length as usize).filter(|b| image.starts(b, id_of(chip)))?;
    let same_start = |other: &[u8]| bytes.iter().zip(other).take(4096).all(|(a, b)| a == b);
    let known = saved.iter().chain(written).any(|b| b.starts_with(bytes))
        || (image.sha256.is_none() && written.iter().any(|b| same_start(b)));
    let own_name = image.details.as_ref().map(|d| d.name.as_str());
    (!known).then(|| Held { slot, name: names::suggest(own_name, bytes, rules) })
}

/// The writes as a list that can be cut anywhere. All of them are inside `ranges`, which have an offset and a size.
pub(crate) fn steps(writes: Vec<Write>, ranges: &[(u32, u32)], record: &Partition, flash_size: u32) -> Option<Steps> {
    let compared: Option<Vec<FlashRange>> =
        ranges.iter().map(|(at, size)| FlashRange::new(*at, *size, flash_size)).collect();
    Steps::new(writes, compared?, record.offset as usize..(record.offset + record.size) as usize)
}

/// A list of writes in the making.
pub(crate) struct List<'a> {
    pub(crate) places: &'a Places,
    /// As it is after the writes so far.
    pub(crate) otadata: Otadata,
    /// The record that counts, and its sector. `None` leaves it alone: the loader goes by otadata.
    pub(crate) record: Option<(u32, Record)>,
    pub(crate) writes: Vec<Write>,
}

impl List<'_> {
    /// Lets otadata name `slot`, and then the record.
    pub(crate) fn choose(&mut self, slot: u8) -> Option<()> {
        self.writes.push(choice(self.places, &mut self.otadata, slot)?);
        if let Some((_, record)) = &mut self.record {
            record.chosen = slot;
        }
        self.note()
    }

    /// Writes the record as it is by now, and empties its other sector. The menu app may have written the record after a
    /// cut, and then its own could be the later one.
    pub(crate) fn note_alone(&mut self) -> Option<()> {
        let Some((sector, record)) = &mut self.record else { return Some(()) };
        *sector = 0;
        record.sequence = record.sequence.checked_add(1)?;
        record.otadata_seen = self.otadata.seen();
        let mut bytes = record::encode(record)?;
        bytes.resize(self.places.record.size as usize, 0xFF);
        self.writes.push(Write::new(Part::Record, self.places.record.offset, bytes));
        Some(())
    }

    /// Writes the record as it is by now, into the sector that does not count.
    pub(crate) fn note(&mut self) -> Option<()> {
        let Some((sector, record)) = &mut self.record else { return Some(()) };
        *sector = 1 - *sector;
        record.sequence = record.sequence.checked_add(1)?;
        record.otadata_seen = self.otadata.seen();
        let offset = self.places.record.offset + *sector * SECTOR;
        self.writes.push(Write::new(Part::Record, offset, record::encode(record)?));
        Some(())
    }
}
