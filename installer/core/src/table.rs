use md5::{Digest, Md5};

use crate::bytes::{text, u32_at};

/// The bytes of a table, without the rest of its flash sector.
pub const TABLE_BYTES: usize = 0xC00;
const ENTRY: usize = 32;
const MAX_ENTRIES: usize = 95;
const SECTOR: u32 = 4096;
/// In the flags of an entry. A firmware on ESP-IDF 5.2 or later does not write such a partition.
const READONLY: u32 = 1 << 1;

/// One entry of the table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Partition {
    /// 0 for an app, 1 for data.
    pub kind: u8,
    /// What it is within its type.
    pub subtype: u8,
    /// Where it begins in the flash.
    pub offset: u32,
    /// Its length in bytes.
    pub size: u32,
    /// Its name.
    pub label: String,
    /// Whether a firmware is told not to write it.
    pub readonly: bool,
}

/// The first thing that is wrong with a table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fault {
    /// Erased.
    Empty,
    /// An entry that is none, or no end.
    Damaged,
    /// A partition that is not inside the flash, or not on a sector.
    Outside,
    /// Two partitions share a part of the flash.
    Overlap,
}

/// The table's own check value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Checksum {
    /// It matches the entries.
    Right,
    /// It does not.
    Wrong,
    /// The table has none.
    Missing,
}

/// What a table holds. With a fault, `partitions` still has every entry that lies in the flash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table {
    /// In the order of the table.
    pub partitions: Vec<Partition>,
    /// `None` for a sound table.
    pub fault: Option<Fault>,
    /// The MD5 over the entries.
    pub checksum: Checksum,
}

impl Table {
    /// The first partition of that type and subtype.
    #[must_use]
    pub fn find(&self, kind: u8, subtype: u8) -> Option<&Partition> {
        self.partitions.iter().find(|p| p.kind == kind && p.subtype == subtype)
    }
}

/// The bytes of a table with these partitions, as ESP-IDF writes it. `None` if a name is too long, or there are too many.
#[must_use]
pub fn build(partitions: &[Partition]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    for p in partitions {
        out.extend([0xAA, 0x50, p.kind, p.subtype]);
        out.extend(p.offset.to_le_bytes());
        out.extend(p.size.to_le_bytes());
        out.extend(p.label.as_bytes());
        (p.label.len() <= 16).then(|| out.resize(out.len().next_multiple_of(ENTRY) - 4, 0))?;
        out.extend(if p.readonly { READONLY } else { 0 }.to_le_bytes());
    }
    let sum = Md5::digest(&out);
    out.extend([0xEB, 0xEB]);
    out.extend([0xFF; 14]);
    out.extend(sum);
    (partitions.len() <= MAX_ENTRIES && out.len() < TABLE_BYTES).then(|| out.resize(TABLE_BYTES, 0xFF))?;
    Some(out)
}

/// Reads a table. `flash_size` is what the chip says and not what an image header says.
#[must_use]
pub fn parse(bytes: &[u8], flash_size: u32) -> Table {
    let mut table = Table { partitions: Vec::new(), fault: None, checksum: Checksum::Missing };
    let mut fault = None;
    let mut entries = 0;
    for (i, entry) in bytes.as_chunks::<ENTRY>().0.iter().enumerate() {
        if entry.iter().all(|b| *b == 0xFF) {
            table.fault = if i == 0 { Some(Fault::Empty) } else { fault };
            return table;
        }
        if table.checksum != Checksum::Missing {
            break; // nothing follows the MD5
        }
        if entry.starts_with(&[0xEB, 0xEB]) {
            let sum = Md5::digest(bytes.get(..i * ENTRY).unwrap_or_default());
            table.checksum = if entry.ends_with(&sum) { Checksum::Right } else { Checksum::Wrong };
            continue;
        }
        entries += 1;
        let (Some(&[0xAA, 0x50, kind, subtype]), Some(offset), Some(size), Some(label), true) =
            (entry.first_chunk(), u32_at(entry, 4), u32_at(entry, 8), entry.get(12..28), entries <= MAX_ENTRIES)
        else {
            break;
        };
        let readonly = u32_at(entry, 28).is_some_and(|flags| flags & READONLY != 0);
        if size == 0 || offset % SECTOR != 0 || offset > flash_size || size > flash_size - offset {
            fault = fault.or(Some(Fault::Outside));
            continue;
        }
        if table.partitions.iter().any(|o| offset < o.offset + o.size && o.offset < offset + size) {
            fault = fault.or(Some(Fault::Overlap));
        }
        table.partitions.push(Partition { kind, subtype, offset, size, label: text(label), readonly });
    }
    table.fault = Some(Fault::Damaged);
    table
}
