//! Which revisions of a chip an image may go to, as ESP-IDF v5.5.5's loader asks before it starts one: those of the chip
//! and those of its fuse block. common/testdata/revisions.txt has the cases.
use crate::answers::{Answers, Stop};
use crate::chip::{Chip, FuseRegister, Operation, CHIPS};
use crate::image::Image;

/// The fuse words that say it. The unit's address and its optional id are in other words, which are not read.
pub(crate) struct Words {
    /// Bit 0: a highest revision of the chip no longer counts. Bit 1: the same for the fuse block.
    pub(crate) lifted: FuseRegister,
    /// The fuse block's minor revision, in bits 24 to 26, and the lower part of the chip's, in bits 18 to 20.
    pub(crate) minor: FuseRegister,
    /// The upper bit of the chip's minor revision, bit 23, and its major one, in bits 24 and 25. Only `raw` asks for it:
    /// esptool gives the chip's revision by itself.
    pub(crate) high: FuseRegister,
    /// Its major revision, in bits 0 and 1.
    pub(crate) major: FuseRegister,
}

/// The revisions of a reader's chip. Each is major times 100 plus minor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Revisions {
    chip: u16,
    block: u16,
    chip_lifted: bool,
    block_lifted: bool,
}

/// Asks for the words. One that cannot be read is no fault of the reader here: it matters only to who writes a new
/// firmware, and must not stand in the way of a restore.
pub(crate) fn ask(chip: &Chip, answers: &Answers) -> Result<(), Stop> {
    let Words { lifted, minor, major, .. } = &chip.revisions;
    let open = [*lifted, *minor, *major].into_iter().find(|word| !answers.fuses.contains_key(word));
    open.map_or(Ok(()), |word| Err(Stop::Ask(Operation::ReadFuse(word))))
}

impl Revisions {
    /// `None` if one of them is not known. Only the numbers are kept, and never the words.
    #[must_use]
    pub fn of(answers: &Answers) -> Option<Self> {
        let id = answers.security.as_ref()?.as_ref()?.chip_id;
        let words = &CHIPS.iter().find(|c| u32::from(c.id) == id)?.revisions;
        let word = |register| answers.fuses.get(&register).copied().flatten();
        Self::new(answers.revision()?, [word(words.lifted)?, word(words.minor)?, word(words.major)?])
    }

    /// `chip` is the revision as esptool gives it, such as `v0.2`. The words are the ones that [`check`](crate::check)
    /// asks for last of the fuses, in that order. `None` if the revision is none.
    #[must_use]
    pub fn new(chip: &str, [lifted, minor, major]: [u32; 3]) -> Option<Self> {
        let block = u16::try_from((major & 0b11) * 100 + ((minor >> 24) & 0b111)).ok()?;
        Some(Self { chip: number(chip)?, block, chip_lifted: lifted & 1 != 0, block_lifted: lifted & 2 != 0 })
    }

    /// Whether the loader of a reader with this chip starts the image, as far as its revisions go.
    #[must_use]
    pub fn take(&self, image: &Image) -> bool {
        let fits = |is: u16, [lowest, highest]: [Option<u16>; 2], lifted: bool| {
            lowest.is_none_or(|l| l <= is) && (lifted || highest.is_none_or(|h| is <= h))
        };
        fits(self.chip, image.revisions, self.chip_lifted) && fits(self.block, image.blocks, self.block_lifted)
    }
}

/// A revision as esptool gives it, such as `v0.2`.
fn number(revision: &str) -> Option<u16> {
    let (major, minor) = revision.strip_prefix('v')?.split_once('.')?;
    major.parse::<u16>().ok()?.checked_mul(100)?.checked_add(minor.parse().ok()?)
}
