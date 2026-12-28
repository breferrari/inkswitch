//! Whether a backup may be written back. It repairs, so a damaged loader or table does not stop it.
use std::fmt;

use crate::backup::Description;
use crate::chip::FlashRange;
use crate::report::{Refusal, Report};

/// Why a backup may not be written back to this reader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestoreRefusal {
    /// What `check` found, without what a restore repairs.
    Reader(Vec<Refusal>),
    /// The backup is from another chip.
    Chip,
    /// The backup is not as long as the reader's flash.
    Length,
}

impl fmt::Display for RestoreRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Reader(why) => {
                let why: Vec<String> = why.iter().map(ToString::to_string).collect();
                f.write_str(&why.join(", and "))
            }
            Self::Chip => f.write_str("the backup is from another chip"),
            Self::Length => f.write_str("the backup is not as long as the reader's flash"),
        }
    }
}

/// What to write: the whole flash. `reader` is what `check` found, and `flash` the whole flash as its id has it.
///
/// # Errors
/// Says why nothing may be written.
pub fn range(reader: &Report, flash: Option<FlashRange>, backup: &Description) -> Result<FlashRange, RestoreRefusal> {
    let why = beyond_the_table(reader);
    if !why.is_empty() {
        return Err(RestoreRefusal::Reader(why));
    }
    if reader.chip.as_ref() != Some(&backup.chip) {
        return Err(RestoreRefusal::Chip);
    }
    flash.filter(|f| u64::from(f.length()) == backup.hashes.bytes).ok_or(RestoreRefusal::Length)
}

/// The reasons to refuse that a new table does not take away.
pub(crate) fn beyond_the_table(reader: &Report) -> Vec<Refusal> {
    let table = |r: &Refusal| matches!(r, Refusal::TableFault(_) | Refusal::TableChecksum | Refusal::UnknownTable);
    reader.refusals.iter().filter(|r| !table(r)).cloned().collect()
}
