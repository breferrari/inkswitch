use crate::bytes::{array, text, u16_at, u32_at};
use crate::crc32;

const VERSION: u16 = 1;
const BYTES: usize = 220;

/// What a slot held when it was last seen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    /// As its image gives it.
    pub name: String,
    /// As its image gives it.
    pub version: String,
    /// The hash that the image carries.
    pub sha256: [u8; 32],
}

/// A record of version 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    /// The later of two records has the higher number.
    pub sequence: u32,
    /// 0 or 1.
    pub chosen: u8,
    /// Whether the menu opens at every start, a wake included.
    pub always_ask: bool,
    /// How often the chosen slot did not start.
    pub failed_starts: u8,
    /// Whether the slots changed since the record was written.
    pub layout_changed: bool,
    /// The two sequence numbers of otadata when they were last seen.
    pub otadata_seen: [u32; 2],
    /// Both slots.
    pub slots: [Identity; 2],
}

/// What one of the record's two sectors holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sector {
    /// Empty, or damaged.
    Unusable,
    /// Whole, and from a later version of inkswitch.
    Later,
    /// A record that this version reads.
    Valid(Box<Record>),
}

/// Reads one sector of the record's partition.
#[must_use]
pub fn decode(sector: &[u8]) -> Sector {
    if let (Some(version), Some(length)) = (u16_at(sector, 4), u16_at(sector, 6)) {
        let length = usize::from(length);
        let body = length.checked_sub(4).filter(|b| *b >= 8).and_then(|b| sector.get(..b));
        // The CRC comes before the version is believed: a changed bit in it must not look like a later version.
        if let (true, true, Some(body)) = (sector.starts_with(b"ISWR"), version >= VERSION, body) {
            if u32_at(sector, body.len()) == Some(crc32(body)) {
                if version > VERSION {
                    return Sector::Later;
                }
                if length == BYTES {
                    return fields(sector).map_or(Sector::Unusable, |r| Sector::Valid(Box::new(r)));
                }
            }
        }
    }
    Sector::Unusable
}

fn fields(sector: &[u8]) -> Option<Record> {
    let [chosen, mode, failed_starts, layout] = array(sector, 12)?;
    if chosen > 1 || mode > 1 || layout > 1 {
        return None;
    }
    let slot = |at: usize| {
        Some(Identity {
            name: text(sector.get(at..at + 32)?),
            version: text(sector.get(at + 32..at + 64)?),
            sha256: array(sector, at + 64)?,
        })
    };
    Some(Record {
        sequence: u32_at(sector, 8)?,
        chosen,
        always_ask: mode == 1,
        failed_starts,
        layout_changed: layout == 1,
        otadata_seen: [u32_at(sector, 16)?, u32_at(sector, 20)?],
        slots: [slot(24)?, slot(120)?],
    })
}
