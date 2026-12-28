//! What the slots hold once inkswitch is there, and the writes that change what starts.
use crate::backup::CheckedBackup;
use crate::image::{Content, Image};
use crate::list::{choice, Places};
use crate::names;
use crate::otadata::Otadata;
use crate::record::{self, Record, Sector};
use crate::report::Slot;
use crate::steps::{Part, Write};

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
