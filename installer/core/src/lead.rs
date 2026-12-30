//! Leads through a list of writes, one question or one write at a time. It touches no port: whoever talks to the reader
//! answers.
//!
//! [`Look`] finds with which write to begin. [`Lead`] needs that and the typed yes. It looks once more, and then goes
//! through the writes. What is asked next depends on the last answer alone, and a write is never asked for twice.

mod look;
mod stop;
mod writes;

use crate::backup::CheckedBackup;
use crate::chip::FlashRange;
use crate::steps::{Part, Steps};

pub use look::{Found, Look, Looked};
pub use stop::{State, Stopped, Why};
pub use writes::{Lead, Led};

/// What is written, and the reader that it is for. The same one goes into each call of a [`Look`] and its [`Lead`].
#[derive(Clone, Copy)]
pub struct Job<'a> {
    /// The address of the reader that the backup is from. It is compared and never shown.
    pub address: &'a str,
    /// The writes.
    pub work: Work<'a>,
}

/// What a [`Job`] writes.
#[derive(Clone, Copy)]
pub enum Work<'a> {
    /// The list of a command, and the backup that it was made from.
    List(&'a CheckedBackup, &'a Steps),
    /// These bytes from the beginning of the flash on, in one write: a whole backup.
    Whole(&'a [u8]),
    /// The same in pieces of [`PIECE`] bytes. Each is compared first and written only if it differs, so a run after a cut
    /// writes what is left. At the end all of it is compared once more.
    Pieces(&'a [u8]),
}

/// How long a piece of [`Work::Pieces`] is: a whole block of the flash, which it erases at once.
pub const PIECE: usize = 0x1_0000;

/// What is asked. Each has the answer that fits it, and [`Answer::Failed`] fits all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask<'a> {
    /// The address of the reader that is connected now: [`Answer::Address`].
    Address,
    /// Whether the flash holds these bytes from there on: [`Answer::Holds`].
    Compare {
        /// Where they begin.
        offset: u32,
        /// What they are.
        bytes: &'a [u8],
    },
    /// The bytes of this range: [`Answer::Bytes`].
    Read(FlashRange),
    /// Whatever has to be there before the first write, such as a note of what begins: [`Answer::Done`].
    Ready,
    /// To erase this place and write to it: [`Answer::Done`].
    Write {
        /// Where the bytes begin.
        offset: u32,
        /// What they are.
        bytes: &'a [u8],
    },
}

/// An answer to an [`Ask`]. One that does not fit it ends the work, like a failure.
///
/// It has no `Debug`, because it may hold the address of a reader or its flash.
pub enum Answer {
    /// Nothing was asked yet. Only for the first call.
    Begin,
    /// The address of the reader.
    Address(String),
    /// Whether the flash holds the bytes.
    Holds(bool),
    /// The bytes that were read.
    Bytes(Vec<u8>),
    /// It was done.
    Done,
    /// It failed, and why.
    Failed(String),
}

/// The write that the work is at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    /// What is written. `None` for a whole backup and its pieces.
    pub part: Option<Part>,
    /// Which write it is, from 1 on.
    pub number: usize,
    /// How many there are in the whole list, with those that an earlier run did.
    pub of: usize,
}

impl Place {
    /// Whether it is the last write.
    #[must_use]
    pub fn is_last(&self) -> bool {
        self.number == self.of
    }
}
