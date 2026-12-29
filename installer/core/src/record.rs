use crate::bytes::{array, text, u16_at, u32_at};
use crate::crc32;

const VERSION: u16 = 1;
const BYTES: usize = 252;
/// Behind the record, and only while it is known: the hash of the overwritten firmware, and a CRC over the record's own and it.
/// A CRC over the whole record would not tell two records apart: over something and its own CRC it is always the same.
const WITH_HASH: usize = BYTES + 32 + 4;

/// What a slot held when it was last seen.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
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
    /// Whether an update overwrote a firmware, and nobody put it back yet.
    pub layout_changed: bool,
    /// The two sequence numbers of otadata when they were last seen.
    pub otadata_seen: [u32; 2],
    /// Both slots.
    pub slots: [Identity; 2],
    /// The name of the firmware that was overwritten.
    pub displaced: String,
    /// The hash that its image carried. All zero if that is not known.
    pub displaced_sha256: [u8; 32],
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
    whole(sector).unwrap_or(Sector::Unusable)
}

fn whole(sector: &[u8]) -> Option<Sector> {
    let version = u16_at(sector, 4)?;
    let length = usize::from(u16_at(sector, 6)?);
    let body = sector.get(..length.checked_sub(4)?)?;
    if !sector.starts_with(b"ISWR") || version < VERSION || body.len() < 8 {
        return None;
    }
    // The CRC comes before the version is believed: a changed bit in it must not look like a later version.
    if u32_at(sector, body.len())? != crc32(body) {
        return None;
    }
    if version > VERSION {
        return Some(Sector::Later);
    }
    if length != BYTES {
        return None;
    }
    fields(sector).map(|record| Sector::Valid(Box::new(record)))
}

/// The bytes of a record. `None` if it holds what no record can: another slot than 0 or 1, or a text over 32 bytes.
#[must_use]
pub fn encode(record: &Record) -> Option<Vec<u8>> {
    let mut out = b"ISWR".to_vec();
    out.extend(VERSION.to_le_bytes());
    out.extend(u16::try_from(BYTES).ok()?.to_le_bytes());
    out.extend(record.sequence.to_le_bytes());
    out.extend([(record.chosen <= 1).then_some(record.chosen)?, 0, 0, u8::from(record.layout_changed)]);
    for seen in record.otadata_seen {
        out.extend(seen.to_le_bytes());
    }
    let field = |text: &str| {
        let mut bytes = text.as_bytes().to_vec();
        (bytes.len() <= 32).then(|| bytes.resize(32, 0))?;
        Some(bytes)
    };
    for slot in &record.slots {
        out.extend(field(&slot.name)?);
        out.extend(field(&slot.version)?);
        out.extend(slot.sha256);
    }
    out.extend(field(&record.displaced)?);
    out.extend(crc32(&out).to_le_bytes());
    if record.displaced_sha256 != [0; 32] {
        out.extend(record.displaced_sha256);
        out.extend(crc32(out.get(BYTES - 4..)?).to_le_bytes());
    }
    Some(out)
}

/// `None` also if a cut left the record whole, and this not.
fn hash_behind(sector: &[u8]) -> Option<[u8; 32]> {
    let covered = sector.get(BYTES - 4..WITH_HASH - 4)?;
    (u32_at(sector, WITH_HASH - 4)? == crc32(covered)).then(|| array(sector, BYTES))?
}

fn fields(sector: &[u8]) -> Option<Record> {
    let [chosen, unused, _, layout] = array(sector, 12)?;
    if chosen > 1 || unused > 1 || layout > 1 {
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
        layout_changed: layout == 1,
        otadata_seen: [u32_at(sector, 16)?, u32_at(sector, 20)?],
        slots: [slot(24)?, slot(120)?],
        displaced: text(sector.get(216..248)?),
        displaced_sha256: hash_behind(sector).unwrap_or_default(),
    })
}
