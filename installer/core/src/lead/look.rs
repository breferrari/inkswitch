//! Looks at a reader before the first write: whether it is that of the backup, and which writes are done already.

use std::collections::VecDeque;

use super::{Answer, Ask, Job, Why, Work};
use crate::backup::CheckedBackup;
use crate::chip::FlashRange;
use crate::steps::Steps;

/// To read a whole range that differs would take minutes, and most of it is the same.
const PIECE: u32 = 1 << 20;

/// What is on the reader before the first write.
#[derive(Clone, PartialEq, Eq)]
pub struct Found {
    /// The write to begin with, from 0 on. As many as there are if all are done.
    pub begin: usize,
    /// As long as the flash. Only what the list compares is in it.
    pub flash: Vec<u8>,
}

impl Found {
    /// What a look finds if nothing changed since the backup and nothing was written yet. A [`Lead`](super::Lead) from it stops
    /// before the first write if the reader is any other way.
    #[must_use]
    pub fn as_saved(backup: &CheckedBackup, steps: &Steps) -> Self {
        let mut flash = vec![0xFF; backup.flash().len()];
        for range in steps.compared() {
            let begin = range.offset() as usize;
            let bytes = backup.bytes(*range);
            if let Some(place) = flash.get_mut(begin..begin + bytes.len()) {
                place.copy_from_slice(bytes);
            }
        }
        Self { begin: 0, flash }
    }
}

/// What comes next in a [`Look`].
pub enum Looked<'a> {
    /// This has to be answered.
    Ask(Ask<'a>),
    /// The end: with which write to begin.
    Found(Found),
    /// The end: nothing may be written, and why.
    No(Why),
}

#[derive(Clone, Copy)]
enum Question {
    Address,
    Range(FlashRange),
    Piece(FlashRange),
    Read(FlashRange),
}

/// Looks at a reader for a [`Work::List`]. For a whole backup it only finds out which
/// reader it is.
#[derive(Default)]
pub struct Look {
    asked: Option<Question>,
    open: VecDeque<Question>,
    flash: Vec<u8>,
}

impl Look {
    /// Takes the answer to the last question, and gives the next one or the end.
    pub fn next<'a>(&mut self, job: &Job<'a>, answer: Answer) -> Looked<'a> {
        if let Err(why) = self.take(job, answer) {
            // An end stays one, whatever comes afterwards.
            *self = Self::default();
            return Looked::No(why);
        }
        self.asked = self.open.pop_front();
        match (self.asked, job.work) {
            (Some(Question::Address), _) => Looked::Ask(Ask::Address),
            (Some(Question::Range(range) | Question::Piece(range)), Work::List(backup, _)) => {
                Looked::Ask(Ask::Compare { offset: range.offset(), bytes: backup.bytes(range) })
            }
            (Some(Question::Read(range)), _) => Looked::Ask(Ask::Read(range)),
            (None, Work::List(backup, steps)) => {
                let done = steps.done(backup, &self.flash);
                done.map_or(Looked::No(Why::Neither), |begin| {
                    Looked::Found(Found { begin, flash: std::mem::take(&mut self.flash) })
                })
            }
            (_, Work::Whole(_) | Work::Pieces(_)) => Looked::Found(Found { begin: 0, flash: Vec::new() }),
        }
    }

    /// What it read before it ended with [`Why::Neither`], as [`Found::flash`] has it. A reader that was cut in one list can be held
    /// against another one with it.
    #[must_use]
    pub fn read(self) -> Vec<u8> {
        self.flash
    }

    fn take(&mut self, job: &Job, answer: Answer) -> Result<(), Why> {
        match (self.asked, answer, job.work) {
            (None, Answer::Begin, work) => {
                self.open.push_back(Question::Address);
                if let Work::List(backup, steps) = work {
                    self.flash = vec![0xFF; backup.flash().len()];
                    self.open.extend(steps.compared().iter().map(|range| Question::Range(*range)));
                }
            }
            (Some(Question::Address), Answer::Address(address), _) if address == job.address => {}
            (Some(Question::Address), Answer::Address(_), _) => return Err(Why::OtherReader),
            (Some(Question::Range(range) | Question::Piece(range)), Answer::Holds(true), Work::List(backup, _)) => {
                self.put(range, backup.bytes(range));
            }
            (Some(Question::Range(range)), Answer::Holds(false), Work::List(backup, _)) => {
                pieces(range, backup).rev().for_each(|piece| self.open.push_front(Question::Piece(piece)));
            }
            (Some(Question::Piece(range)), Answer::Holds(false), _) => self.open.push_front(Question::Read(range)),
            (Some(Question::Read(range)), Answer::Bytes(bytes), _) if bytes.len() == range.length() as usize => {
                self.put(range, &bytes);
            }
            (_, answer, _) => return Err(Why::of(answer)),
        }
        Ok(())
    }

    fn put(&mut self, range: FlashRange, bytes: &[u8]) {
        let begin = range.offset() as usize;
        if let Some(place) = self.flash.get_mut(begin..begin + bytes.len()) {
            place.copy_from_slice(bytes);
        }
    }
}

fn pieces(range: FlashRange, backup: &CheckedBackup) -> impl DoubleEndedIterator<Item = FlashRange> {
    let end = range.offset() + range.length();
    let size = u32::try_from(backup.flash().len()).unwrap_or(u32::MAX);
    let begins = (range.offset()..end).step_by(PIECE as usize);
    begins.filter_map(move |at| FlashRange::new(at, PIECE.min(end - at), size))
}
