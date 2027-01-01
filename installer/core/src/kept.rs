//! A list of writes on its own, for a page that is opened anew after a cut. It is the very list that the owner said yes to, so nothing is
//! planned again. It holds no settings of a firmware, because no list compares or writes them.

use std::ops::Range;

use sha2::{Digest, Sha256};

use crate::backup::Before;
use crate::bytes::{array, u32_at};
use crate::chip::FlashRange;
use crate::steps::{Part, Piece, Steps, Write, SECTOR};

/// How it begins. The last sign is the number of the format.
const MAGIC: &[u8; 8] = b"iswlist1";
const SUM: usize = 32;

/// A list of writes with the reader that it is for.
pub struct Kept {
    /// The address of that reader. It is compared and never shown.
    pub address: String,
    /// What the list compares, as it was before the first write.
    pub before: Before,
    /// The writes.
    pub steps: Steps,
}

impl Kept {
    /// The bytes to keep. `None` if a later run could not go by them, which is so for no list of a plan.
    ///
    /// All numbers have four bytes, the lowest first. In their order: the format, the length of the flash, the address, what
    /// [`Steps`] knows beside the writes, each range that is compared with what it held, and each write. At the end is the SHA-256 of it all.
    #[must_use]
    pub fn to_bytes(address: &str, before: &Before, steps: &Steps) -> Option<Vec<u8>> {
        let mut to = MAGIC.to_vec();
        number(&mut to, before.flash().len())?;
        long(&mut to, address.as_bytes())?;
        let (loose, loose_from, nothing_until) = steps.rest();
        for it in [loose.start, loose.end, loose_from, nothing_until, steps.compared().len()] {
            number(&mut to, it)?;
        }
        for range in steps.compared() {
            let held = before.bytes(*range);
            // Most of a slot is erased, and that end is left out.
            let end = held.iter().rposition(|byte| *byte != 0xFF).map_or(0, |at| at + 1);
            number(&mut to, range.offset() as usize)?;
            number(&mut to, range.length() as usize)?;
            long(&mut to, held.get(..end)?)?;
        }
        number(&mut to, steps.count())?;
        let mut flash = before.flash().to_vec();
        for write in steps.all() {
            to.extend(tag(write.part));
            number(&mut to, write.offset as usize)?;
            long(&mut to, &write.bytes)?;
            // What has to be there is there after the writes before this one, so its place says enough.
            let needs = write.needs.as_ref().map_or(0..0, |piece| span(piece.offset, piece.bytes.len()));
            if write.needs.as_ref().is_some_and(|piece| flash.get(needs.clone()) != Some(piece.bytes.as_slice())) {
                return None;
            }
            number(&mut to, needs.start)?;
            number(&mut to, needs.len())?;
            write.apply(&mut flash);
        }
        let sum = Sha256::digest(&to);
        to.extend(sum);
        Some(to)
    }

    /// Reads them again. `None` for what is damaged or of another format: then there is no list to go on with.
    #[must_use]
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let (all, sum) = bytes.split_at_checked(bytes.len().checked_sub(SUM)?)?;
        if Sha256::digest(all).as_slice() != sum {
            return None;
        }
        let mut from = From { bytes: all, at: 0 };
        if from.take(MAGIC.len())? != MAGIC {
            return None;
        }
        let size = from.number()?;
        let address = String::from_utf8(from.long()?.to_vec()).ok()?;
        let loose = from.number()? as usize..from.number()? as usize;
        let (loose_from, nothing_until) = (from.number()? as usize, from.number()? as usize);
        let mut flash = vec![0xFF; size as usize];
        let mut compared = Vec::new();
        for _ in 0..from.number()? {
            let range = FlashRange::new(from.number()?, from.number()?, size)?;
            let held = from.long()?;
            let fits = held.len() <= range.length() as usize;
            flash.get_mut(span(range.offset(), held.len())).filter(|_| fits)?.copy_from_slice(held);
            compared.push(range);
        }
        let before = Before::new(flash.clone());
        let mut writes = Vec::new();
        for _ in 0..from.number()? {
            let part = part(array(from.take(2)?, 0)?)?;
            let (offset, bytes) = (from.number()?, from.long()?.to_vec());
            let (at, length) = (from.number()?, from.number()? as usize);
            let needs = match length {
                0 => None,
                _ => Some(Piece { offset: at, bytes: flash.get(span(at, length))?.to_vec() }),
            };
            let is_whole =
                (offset as usize).is_multiple_of(SECTOR) && bytes.len().is_multiple_of(SECTOR) && !bytes.is_empty();
            let write = Write { part, offset, bytes, needs };
            if !is_whole || write.range().end > flash.len() {
                return None;
            }
            write.apply(&mut flash);
            writes.push(write);
        }
        let steps = Steps::new(writes, compared, loose)?.loose_from(loose_from).nothing_until(nothing_until);
        (from.at == all.len()).then_some(Self { address, before, steps })
    }
}

fn span(offset: u32, length: usize) -> Range<usize> {
    offset as usize..offset as usize + length
}

fn number(to: &mut Vec<u8>, number: usize) -> Option<()> {
    to.extend(u32::try_from(number).ok()?.to_le_bytes());
    Some(())
}

/// Bytes with their length before them.
fn long(to: &mut Vec<u8>, bytes: &[u8]) -> Option<()> {
    number(to, bytes.len())?;
    to.extend(bytes);
    Some(())
}

fn tag(part: Part) -> [u8; 2] {
    match part {
        Part::Firmware(slot) => [0, slot],
        Part::Choice(slot) => [1, slot],
        Part::Menu => [2, 0],
        Part::Record => [3, 0],
        Part::Loader => [4, 0],
        Part::Table => [5, 0],
        Part::Old => [6, 0],
        Part::Rest => [7, 0],
    }
}

fn part(tag: [u8; 2]) -> Option<Part> {
    Some(match tag {
        [0, slot @ 0..=1] => Part::Firmware(slot),
        [1, slot @ 0..=1] => Part::Choice(slot),
        [2, 0] => Part::Menu,
        [3, 0] => Part::Record,
        [4, 0] => Part::Loader,
        [5, 0] => Part::Table,
        [6, 0] => Part::Old,
        [7, 0] => Part::Rest,
        _ => return None,
    })
}

/// Bytes that are read from the first one on.
struct From<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> From<'a> {
    fn take(&mut self, length: usize) -> Option<&'a [u8]> {
        let taken = self.bytes.get(self.at..self.at.checked_add(length)?)?;
        self.at += length;
        Some(taken)
    }

    fn number(&mut self) -> Option<u32> {
        u32_at(self.take(4)?, 0)
    }

    fn long(&mut self) -> Option<&'a [u8]> {
        let length = self.number()? as usize;
        self.take(length)
    }
}
