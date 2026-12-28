use std::collections::BTreeMap;

use crate::chip::{FlashId, FlashRange, FuseRegister, Operation, SecurityInfo};

pub(crate) const SECTOR: u32 = 4096;

/// What a reader has answered so far. A question that failed is kept as failed.
#[derive(Debug, Default, Clone)]
pub struct Answers {
    pub(crate) security: Option<Option<SecurityInfo>>,
    pub(crate) flash_id: Option<Option<FlashId>>,
    pub(crate) fuses: BTreeMap<FuseRegister, Option<u32>>,
    flash: BTreeMap<FlashRange, Option<Vec<u8>>>,
}

impl Answers {
    /// The answer to [`Operation::SecurityInfo`], or `None` if it failed.
    pub fn security(&mut self, answer: Option<SecurityInfo>) {
        self.security = Some(answer);
    }

    /// The answer to [`Operation::FlashId`], or `None` if it failed.
    pub fn flash_id(&mut self, answer: Option<FlashId>) {
        self.flash_id = Some(answer);
    }

    /// The answer to [`Operation::ReadFuse`], or `None` if it failed.
    pub fn fuse(&mut self, register: FuseRegister, answer: Option<u32>) {
        self.fuses.insert(register, answer);
    }

    /// The answer to [`Operation::ReadFlash`], or `None` if it failed. An answer of another length counts as failed.
    pub fn flash(&mut self, range: FlashRange, answer: Option<Vec<u8>>) {
        let whole = answer.filter(|bytes| u32::try_from(bytes.len()) == Ok(range.length()));
        self.flash.insert(range, whole);
    }

    /// The flash chip's id, if it was answered.
    #[must_use]
    pub fn known_flash_id(&self) -> Option<&FlashId> {
        self.flash_id.as_ref()?.as_ref()
    }

    /// All of the flash, if its size is known.
    #[must_use]
    pub fn whole_flash(&self) -> Option<FlashRange> {
        let size = self.known_flash_id()?.size()?;
        FlashRange::new(0, size, size)
    }

    /// The revision of the main chip, such as `v0.2`.
    #[must_use]
    pub fn revision(&self) -> Option<&str> {
        self.known_flash_id().map(|id| id.revision.as_str())
    }

    /// Bytes from an answer that is there, or whole sectors to ask for.
    pub(crate) fn bytes(&self, offset: u32, length: u32, flash_size: u32) -> Result<&[u8], Stop> {
        let end = offset.checked_add(length).ok_or(Stop::Unreadable)?;
        for (range, answer) in &self.flash {
            if range.offset() <= offset && end <= range.offset() + range.length() {
                let from = (offset - range.offset()) as usize;
                let bytes = answer.as_ref().ok_or(Stop::Unreadable)?;
                return bytes.get(from..from + length as usize).ok_or(Stop::Unreadable);
            }
        }
        let first = offset - offset % SECTOR;
        let last = end.checked_next_multiple_of(SECTOR).ok_or(Stop::Unreadable)?;
        let range = FlashRange::new(first, last - first, flash_size).ok_or(Stop::Unreadable)?;
        Err(Stop::Ask(Operation::ReadFlash(range)))
    }
}

/// Why a rule cannot go on.
pub(crate) enum Stop {
    Ask(Operation),
    Unreadable,
}
