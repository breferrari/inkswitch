//! Whether a backup may be written back. It repairs, so a damaged loader or table does not stop it.
use std::fmt;

use crate::backup::Description;
use crate::chip::FlashRange;
use crate::image::Content;
use crate::report::{Refusal, Report, Slot};
use crate::revisions::Revisions;

/// Why a backup may not be written back to this reader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestoreRefusal {
    /// What `check` found, without what a restore repairs.
    Reader(Vec<Refusal>),
    /// The backup is from another chip.
    Chip,
    /// The backup is not as long as the reader's flash.
    Length,
    /// The backup is from this reader, so it needs no leave to go to another one.
    OneReader,
    /// The backups are from two models.
    Model,
    /// What is in the backup, or on the reader, does not tell the model.
    UnknownModel,
    /// A firmware in the backup is for other revisions of the chip or of its fuses than the reader's.
    Revision,
    /// The revisions of the reader's chip and of its fuses are not known, so no firmware can be compared with it.
    UnknownRevision,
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
            Self::OneReader => f.write_str("it is from this reader itself. Leave out --other-reader"),
            Self::Model => f.write_str("the backup is from another model of reader"),
            Self::UnknownModel => f.write_str("what is in the backup or on the reader does not tell the model"),
            Self::Revision => {
                f.write_str("a firmware in the backup is for another revision of the chip or of its fuses")
            }
            Self::UnknownRevision => f.write_str("the revision of the reader's chip or of its fuses is not known"),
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

/// The reader that a backup of another one goes to.
#[derive(Debug, Clone, Copy)]
pub struct Target<'a> {
    /// Its address.
    pub mac: &'a str,
    /// The revisions of its chip, or `None` if they cannot be read.
    pub revisions: Option<Revisions>,
    /// Its model, as what is or was on it tells.
    pub model: Option<&'a str>,
}

/// Whether the backup of one reader may go to another one. `holds` is what is inside the backup. [`range`] still has to
/// agree: it asks for the chip and the length.
///
/// # Errors
/// Says why nothing may be written.
pub fn between(backup: &Description, holds: &Report, to: Target) -> Result<(), RestoreRefusal> {
    if backup.mac == to.mac {
        return Err(RestoreRefusal::OneReader);
    }
    match (holds.model.as_deref(), to.model) {
        (Some(a), Some(b)) if a == b => {}
        (Some(_), Some(_)) => return Err(RestoreRefusal::Model),
        _ => return Err(RestoreRefusal::UnknownModel),
    }
    let Some(is) = to.revisions else { return Err(RestoreRefusal::UnknownRevision) };
    let fits = |slot: &Slot| !matches!(&slot.content, Content::Image(image) if !is.take(image));
    if holds.slots.iter().all(fits) {
        Ok(())
    } else {
        Err(RestoreRefusal::Revision)
    }
}

/// Whether nothing stands against this reader but what a restore repairs.
#[must_use]
pub fn may_be_written(reader: &Report) -> bool {
    reader.chip.is_some() && beyond_the_table(reader).is_empty()
}

/// The reasons to refuse that a new table does not take away.
pub(crate) fn beyond_the_table(reader: &Report) -> Vec<Refusal> {
    reader.refusals.iter().filter(|r| !r.is_of_the_table()).cloned().collect()
}
