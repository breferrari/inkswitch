//! The app out of a maker's full package: a file that holds a flash from its first byte on, with a loader and a table.
//! Of all that is in it only the firmware is taken, as it is. Nothing is decrypted.

use std::fmt;

use crate::check::TABLE_AT;
use crate::image::{self, Content};
use crate::table::{self, Checksum, Partition, TABLE_BYTES};

/// Why no firmware is taken from a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackageRefusal {
    /// It is an app alone already.
    App,
    /// It is as long as the reader's flash and holds saved settings.
    Backup,
    /// It holds no partition table that can be trusted, so nobody knows what lies where.
    NoTable,
    /// It ends inside a firmware, or a firmware in it does not match its own checksum or hash.
    Damaged,
    /// Where a firmware belongs is something else. An encrypted one looks like that.
    Unreadable,
    /// The table names no place for a firmware, or each of them is empty.
    NoFirmware,
    /// The firmware carries no hash, so nothing proves that it was taken unchanged.
    NoHash,
    /// It holds this many firmwares, and which one is meant cannot be told.
    Several(usize),
}

impl fmt::Display for PackageRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::App => f.write_str("the file is a firmware alone, and no full package"),
            Self::Backup => {
                f.write_str("the file is a backup of a reader, with its settings. A backup is restored whole")
            }
            Self::NoTable => f.write_str("the file holds no partition table that fits, so it is no full package"),
            Self::Damaged => f.write_str("the firmware in the file is damaged or cut off. Download the file again"),
            Self::Unreadable => f.write_str("the firmware in the file cannot be read. It may be encrypted"),
            Self::NoFirmware => f.write_str("the file holds no firmware"),
            Self::NoHash => f.write_str("the firmware in the file has no hash, so nothing shows that it is whole"),
            Self::Several(n) => write!(f, "the file holds {n} firmwares, and which one is meant cannot be told"),
        }
    }
}

impl std::error::Error for PackageRefusal {}

/// The one firmware in a full package, unchanged. Whether it fits a reader is for [`crate::add::Released`] to say.
/// `flash_bytes` is the size of the reader's flash.
///
/// # Errors
/// Says why none is taken.
pub fn firmware(file: &[u8], flash_bytes: u32) -> Result<&[u8], PackageRefusal> {
    let at = TABLE_AT as usize;
    let table = file.get(at..at + TABLE_BYTES).map(|bytes| table::parse(bytes, flash_bytes));
    let Some(table) = table.filter(|t| t.fault.is_none() && t.checksum != Checksum::Wrong) else {
        return Err(if image::begins(file) { PackageRefusal::App } else { PackageRefusal::NoTable });
    };
    // What lies behind the end of the file is not in the package, and stays erased.
    let inside = |p: &Partition| {
        let end = (p.offset + p.size) as usize;
        file.get(p.offset as usize..end.min(file.len())).unwrap_or_default()
    };
    let empty = |bytes: &[u8]| bytes.iter().all(|b| *b == 0xFF);
    let settings = |p: &&Partition| (p.kind, p.subtype) == (1, 2);
    if file.len() == flash_bytes as usize && !table.partitions.iter().filter(settings).all(|p| empty(inside(p))) {
        return Err(PackageRefusal::Backup);
    }
    let places = table.partitions.iter().filter(|p| p.kind == 0).map(inside).filter(|bytes| !empty(bytes));
    let found = places.map(whole).collect::<Result<Vec<_>, _>>()?;
    match found.as_slice() {
        [] => Err(PackageRefusal::NoFirmware),
        [one] => Ok(one),
        more => Err(PackageRefusal::Several(more.len())),
    }
}

/// The image at the start of an app's partition, if its own hash fits it.
fn whole(partition: &[u8]) -> Result<&[u8], PackageRefusal> {
    if !image::begins(partition) {
        return Err(PackageRefusal::Unreadable);
    }
    let size = u32::try_from(partition.len()).map_err(|_| PackageRefusal::Damaged)?;
    let read = |at: u32, n: u32| {
        let bytes = partition.get(at as usize..).and_then(|b| b.get(..n as usize));
        bytes.map(<[u8]>::to_vec).ok_or(PackageRefusal::Damaged)
    };
    let Content::Image(image) = image::read(size, read)? else { return Err(PackageRefusal::Damaged) };
    let bytes = partition.get(..image.length as usize).ok_or(PackageRefusal::Damaged)?;
    if image.sha256.is_none() {
        return Err(PackageRefusal::NoHash);
    }
    if image.starts(bytes, Some(image.chip)) {
        Ok(bytes)
    } else {
        Err(PackageRefusal::Damaged)
    }
}
