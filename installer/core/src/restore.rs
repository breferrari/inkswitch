//! Whether a backup may be written back. It repairs, so a damaged loader or table does not stop it.
use std::fmt;

use crate::add::number;
use crate::backup::Description;
use crate::chip::FlashRange;
use crate::image::Content;
use crate::report::{Refusal, Report, Slot};

/// Why a backup may not be written back to this reader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestoreRefusal {
    /// What `check` found, without what a restore repairs.
    Reader(Vec<Refusal>),
    /// The backup is from another chip.
    Chip,
    /// The backup is not as long as the reader's flash.
    Length,
    /// Both backups are from one reader, so neither is from another one.
    OneReader,
    /// The backups are from two models.
    Model,
    /// What is in one of the backups does not tell the model.
    UnknownModel,
    /// A firmware in the backup is for other revisions of the chip than the reader's.
    Revision,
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
            Self::OneReader => f.write_str("both backups are from the same reader"),
            Self::Model => f.write_str("the backup is from another model of reader"),
            Self::UnknownModel => f.write_str("one of the two backups does not tell which model of reader it is from"),
            Self::Revision => f.write_str("a firmware in the backup is for another revision of the chip"),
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

/// Whether the backup of one reader may go to another one, by a backup of that other one. Each comes with what is inside it.
/// [`range`] still has to agree, with the reader that is connected.
///
/// # Errors
/// Says why nothing may be written.
pub fn between(backup: (&Description, &Report), own: (&Description, &Report)) -> Result<(), RestoreRefusal> {
    let ((from, holds), (to, own_holds)) = (backup, own);
    if from.mac == to.mac {
        return Err(RestoreRefusal::OneReader);
    }
    if from.chip != to.chip {
        return Err(RestoreRefusal::Chip);
    }
    if from.hashes.bytes != to.hashes.bytes {
        return Err(RestoreRefusal::Length);
    }
    match (&holds.model, &own_holds.model) {
        (Some(a), Some(b)) if a == b => {}
        (Some(_), Some(_)) => return Err(RestoreRefusal::Model),
        _ => return Err(RestoreRefusal::UnknownModel),
    }
    let is = number(&to.revision);
    let fits = |slot: &Slot| match &slot.content {
        Content::Image(image) => {
            let [lowest, highest] = image.revisions;
            is.is_some_and(|is| lowest.is_none_or(|l| l <= is) && highest.is_none_or(|h| is <= h))
        }
        _ => true,
    };
    if holds.slots.iter().all(fits) {
        Ok(())
    } else {
        Err(RestoreRefusal::Revision)
    }
}

/// The reasons to refuse that a new table does not take away.
pub(crate) fn beyond_the_table(reader: &Report) -> Vec<Refusal> {
    reader.refusals.iter().filter(|r| !r.is_of_the_table()).cloned().collect()
}
