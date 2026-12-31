//! Why the work stopped, and what the reader does then.

use std::fmt;
use std::ops::Range;

use super::{Answer, Place};
use crate::steps::Part;

/// What a reader does that is started now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// This run wrote nothing, and the reader is as it was found. That does not say that it starts: an earlier run may
    /// have been cut off, and then [`Found::begin`](super::Found) is not 0.
    Untouched,
    /// It starts a whole firmware, or the boot menu.
    Starts,
    /// It may not start until the work is finished or the backup is back.
    MayNotStart,
}

/// Why it stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Why {
    /// Another reader than that of the backup is connected.
    OtherReader,
    /// The reader is not as the backup has it, and not as a cut leaves it.
    Neither,
    /// The reader changed between the look and the yes, or while it was written.
    Changed,
    /// A firmware that has to be whole before this write is not that of the backup.
    NotWhole,
    /// After the write the flash holds something else in this range.
    NotWritten(Range<usize>),
    /// What was asked failed.
    Failed(String),
}

impl fmt::Display for Why {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OtherReader => f.write_str("this backup is from another reader"),
            Self::Neither => f.write_str("the reader is not as the backup has it, and not as a cut leaves it"),
            Self::Changed => f.write_str("the reader changed while the question was open"),
            Self::NotWhole => f.write_str("a firmware that has to be whole now is not the one of the backup"),
            Self::NotWritten(range) => write!(
                f,
                "the flash does not hold what was written from {:#x} to {:#x}. If this happens again, the flash may be worn",
                range.start, range.end
            ),
            Self::Failed(why) => f.write_str(why),
        }
    }
}

impl Why {
    /// For an answer that does not go on.
    pub(super) fn of(answer: Answer) -> Self {
        Self::Failed(match answer {
            Answer::Failed(why) => why,
            _ => "the answer does not fit the question".to_owned(),
        })
    }
}

/// Where the work ended before its end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stopped {
    /// The write that it was at. `None` before the first one.
    pub at: Option<Place>,
    /// Why.
    pub why: Why,
    /// What the reader does now.
    pub state: State,
}

/// What a reader does after a stop at this write. It goes by the part alone and not by how far the write came: nobody
/// knows that after a failure. `is_nothing_yet` is for a reader on which nothing started before, and nothing does yet.
pub(super) fn state(part: Option<Part>, is_nothing_yet: bool) -> State {
    match part {
        None | Some(Part::Loader | Part::Table) => State::MayNotStart,
        Some(_) if is_nothing_yet => State::MayNotStart,
        Some(_) => State::Starts,
    }
}
