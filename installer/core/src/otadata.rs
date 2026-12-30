//! otadata, by which ESP-IDF knows the slot to start: two sectors with an entry each, and the higher sequence counts.
use crate::bytes::{padded, u32_at};
use crate::crc::crc32_from_zero;

const SECTOR: usize = 4096;
// States of an entry, from ESP-IDF's esp_flash_partitions.h. Any other value has no meaning, and the entry counts.
const NEW: u32 = 0;
const PENDING_VERIFY: u32 = 1;
const INVALID: u32 = 3;
const ABORTED: u32 = 4;

/// The two sectors, as a flash has them.
#[derive(Clone)]
pub(crate) struct Otadata([Vec<u8>; 2]);

impl Otadata {
    /// `None` if the bytes are not two sectors.
    pub(crate) fn read(bytes: &[u8]) -> Option<Self> {
        let (first, second) = bytes.split_at_checked(SECTOR)?;
        (second.len() == SECTOR).then(|| Self([first.to_vec(), second.to_vec()]))
    }

    /// What inkswitch's record keeps of each entry: the sequence of an update that was undone, so that the menu app does
    /// not tell of an old one, and all ones for any other.
    pub(crate) fn seen(&self) -> [u32; 2] {
        self.0.each_ref().map(|s| {
            let undone = u32_at(s, 24).is_some_and(|state| [INVALID, ABORTED].contains(&state));
            u32_at(s, 0).filter(|_| undone).unwrap_or(u32::MAX)
        })
    }

    /// Sector, sequence and state of the entry that counts.
    fn active(&self) -> Option<(usize, u32, u32)> {
        let entries = self.0.iter().enumerate().filter_map(|(i, s)| {
            let (sequence, state) = (u32_at(s, 0)?, u32_at(s, 24)?);
            let whole = u32_at(s, 28)? == crc32_from_zero(&sequence.to_le_bytes());
            let counts = whole && sequence != u32::MAX && ![INVALID, ABORTED].contains(&state);
            counts.then_some((i, sequence, state))
        });
        // Of two equal ones ESP-IDF takes the first.
        entries.reduce(|a, b| if b.1 > a.1 { b } else { a })
    }

    /// The slot that starts, 0 or 1. `None` if no entry counts.
    pub(crate) fn slot(&self) -> Option<u8> {
        self.active().map(|(_, sequence, _)| u8::from(sequence % 2 == 0))
    }

    /// The slot that the other entry names, if that one is whole and was not undone: the one that started before.
    pub(crate) fn before(&self) -> Option<u8> {
        let (sector, ..) = self.active()?;
        let mut other = self.clone();
        other.0.get_mut(sector)?.fill(0xFF);
        other.slot()
    }

    /// The sequence of an update into `slot` that was undone.
    pub(crate) fn undone(&self, slot: u8) -> Option<u32> {
        self.seen().into_iter().find(|s| *s != u32::MAX && u8::from(s % 2 == 0) == slot)
    }

    /// Whether the entry that counts is an update that has not said yet that it works.
    pub(crate) fn on_trial(&self) -> bool {
        self.active().is_some_and(|(_, _, state)| [NEW, PENDING_VERIFY].contains(&state))
    }

    /// Lets it name `slot`. Gives the sector to write, which is the one that does not count, and its bytes.
    /// `None` if the sequence is at its end.
    pub(crate) fn name(&mut self, slot: u8) -> Option<(usize, Vec<u8>)> {
        let (sector, last) = self.active().map_or((0, 0), |(i, sequence, _)| (1 - i, sequence));
        let next = last.checked_add(1)?;
        let sequence = if u8::from(next % 2 == 0) == slot { next } else { next.checked_add(1)? };
        let mut entry = sequence.to_le_bytes().to_vec();
        entry.resize(28, 0xFF); // no label, and no state: what the owner chose is not on trial
        entry.extend(crc32_from_zero(&sequence.to_le_bytes()).to_le_bytes());
        let bytes = padded(entry, SECTOR);
        self.0.get_mut(sector)?.clone_from(&bytes);
        (self.slot() == Some(slot)).then_some((sector, bytes))
    }
}
