use sha2::{Digest, Sha256};

use crate::bytes::{array, text, u16_at, u32_at};

const HEADER: u32 = 24;
const SEGMENT_HEADER: u32 = 8;
const MAX_SEGMENTS: u8 = 16;
const DETAILS_AT: u32 = HEADER + SEGMENT_HEADER;
const DETAILS_READ: u32 = 80;
/// Behind them the time and the date of the build, and then the version of ESP-IDF, in 32 bytes.
const IDF: u32 = 112;
/// Behind the names in the app description: the lowest and the highest revision of the fuse block.
const BLOCKS: u32 = 176;
const DETAILS_MAGIC: u32 = 0xABCD_5432;
const HASH: u32 = 32;

/// What an image says about itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    /// The chip it is for, as the image header numbers them.
    pub chip: u16,
    /// With the checksum and the SHA-256, and without a signature behind them.
    pub length: u32,
    /// The hash that the image carries. It is not checked: a damaged image keeps it.
    pub sha256: Option<[u8; 32]>,
    /// `None` if the image has no app description.
    pub details: Option<Details>,
    /// The lowest and the highest chip revision it is for, major times 100 plus minor. `None` where it names none.
    pub revisions: [Option<u16>; 2],
    /// The same for the revision of the chip's fuse block, from the app description.
    pub blocks: [Option<u16>; 2],
}

impl Image {
    /// Whether the loader of a reader with this chip would start it, from its `length` bytes. As ESP-IDF's loader does,
    /// it asks for the chip, the checksum, and the hash if there is one. With a debugger on the chip the loader leaves
    /// the last two out. It also asks for the revisions of the chip and of its fuse block, and for the segments'
    /// addresses. This does not: to call a firmware that works damaged is worse than the other way round.
    pub(crate) fn starts(&self, bytes: &[u8], chip: Option<u16>) -> bool {
        let fits = |hash: [u8; 32]| bytes.split_last_chunk::<32>().is_some_and(|(b, _)| Sha256::digest(b)[..] == hash);
        chip == Some(self.chip) && checksum_fits(bytes, self.sha256.is_some()) && self.sha256.is_none_or(fits)
    }
}

/// Whether the byte before the hash is the XOR of 0xEF and all the segments' data, without their headers.
fn checksum_fits(image: &[u8], hashed: bool) -> bool {
    let end = image.len().checked_sub(if hashed { HASH as usize + 1 } else { 1 });
    let mut rest = image.get(HEADER as usize..).unwrap_or_default();
    let mut sum = 0xEF;
    for _ in 0..image.get(1).copied().unwrap_or(0) {
        let Some((header, behind)) = rest.split_at_checked(SEGMENT_HEADER as usize) else { return false };
        let length = u32_at(header, 4).and_then(|l| usize::try_from(l).ok());
        let Some((data, next)) = length.and_then(|l| behind.split_at_checked(l)) else { return false };
        sum = data.iter().fold(sum, |sum, byte| sum ^ byte);
        rest = next;
    }
    end.and_then(|at| image.get(at)) == Some(&sum)
}

/// The part of the app description that names a firmware. Many carry the name of a library here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Details {
    /// The project's name.
    pub name: String,
    /// The project's version.
    pub version: String,
    /// The version of ESP-IDF that it was built with. Empty if the description ends before it.
    pub idf: String,
}

/// What is in a slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Content {
    /// No app image: erased, or something else.
    None,
    /// It begins like an image and does not end inside its slot.
    Broken,
    /// An image that ends inside its slot.
    Image(Image),
}

/// The first byte of every image.
pub(crate) const MAGIC: u8 = 0xE9;

/// Whether an app with a description begins here, be it whole or not.
pub(crate) fn begins(bytes: &[u8]) -> bool {
    bytes.first() == Some(&MAGIC) && u32_at(bytes, DETAILS_AT as usize) == Some(DETAILS_MAGIC)
}

/// Reads the image in a slot of `slot_size` bytes. `read` gives `length` bytes at an offset of the slot.
///
/// # Errors
/// Only what `read` returns.
pub fn read<E>(slot_size: u32, mut read: impl FnMut(u32, u32) -> Result<Vec<u8>, E>) -> Result<Content, E> {
    if slot_size < HEADER {
        return Ok(Content::None);
    }
    let header = read(0, HEADER)?;
    let (Some(&magic), Some(&segments), Some(chip), Some(&hashed)) =
        (header.first(), header.get(1), u16_at(&header, 12), header.get(23))
    else {
        return Ok(Content::None);
    };
    if magic != MAGIC {
        return Ok(Content::None);
    }
    if segments == 0 || segments > MAX_SEGMENTS {
        return Ok(Content::Broken);
    }

    // `at` never passes slot_size, so no sum below can overflow.
    let mut at = HEADER;
    let mut first = 0;
    for i in 0..segments {
        if slot_size - at < SEGMENT_HEADER {
            return Ok(Content::Broken);
        }
        let segment = read(at, SEGMENT_HEADER)?;
        at += SEGMENT_HEADER;
        let Some(length) = u32_at(&segment, 4).filter(|l| l % 4 == 0 && *l <= slot_size - at) else {
            return Ok(Content::Broken);
        };
        at += length;
        if i == 0 {
            first = length;
        }
    }
    // One byte of checksum ends the last block of 16 bytes. The hash follows, for any byte but 0, as ESP-IDF has it.
    let hashed = hashed != 0;
    let end = 16 - at % 16 + if hashed { HASH } else { 0 };
    if slot_size - at < end {
        return Ok(Content::Broken);
    }
    at += end;
    let sha256 = if hashed { array(&read(at - HASH, HASH)?, 0) } else { None };

    let mut details = None;
    if first >= DETAILS_READ {
        let bytes = read(DETAILS_AT, DETAILS_READ)?;
        if let (Some(DETAILS_MAGIC), Some(version), Some(name)) =
            (u32_at(&bytes, 0), bytes.get(16..48), bytes.get(48..80))
        {
            let idf = if first >= IDF + 32 { text(&read(DETAILS_AT + IDF, 32)?) } else { String::new() };
            details = Some(Details { name: text(name), version: text(version), idf });
        }
    }
    // ESP-IDF takes both values for one that is not set.
    let limit = |bytes: &[u8], at| u16_at(bytes, at).filter(|r| ![0, u16::MAX].contains(r));
    let blocks = if details.is_some() && first >= BLOCKS + 4 {
        let bytes = read(DETAILS_AT + BLOCKS, 4)?;
        [limit(&bytes, 0), limit(&bytes, 2)]
    } else {
        [None, None]
    };
    Ok(Content::Image(Image {
        chip,
        length: at,
        sha256,
        details,
        revisions: [limit(&header, 15), limit(&header, 17)],
        blocks,
    }))
}
