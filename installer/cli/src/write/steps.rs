//! Goes through a list of writes of the core: where to begin, each write, and the comparisons around it.

use std::io::{self, Write};

use inkswitch_core::backup::CheckedBackup;
use inkswitch_core::steps::{self, Part, Steps};
use inkswitch_core::FlashRange;

use super::{waiting, words};
use crate::esptool::{Esptool, Problem};

/// A list, the backup it was made from, and the reader that both are for.
#[derive(Clone, Copy)]
pub(super) struct Job<'a> {
    pub(super) esptool: &'a Esptool<'a>,
    pub(super) mac: &'a str,
    pub(super) backup: &'a CheckedBackup,
    pub(super) steps: &'a Steps,
    pub(super) flash_bytes: u32,
}

/// What is on the reader before the first write of a run.
pub(super) struct Found {
    /// The write to begin with.
    pub(super) begin: usize,
    /// As long as the flash. Only what the list compares is in it.
    pub(super) flash: Vec<u8>,
}

/// The write at which a list stopped.
pub(super) struct Stopped {
    pub(super) part: Part,
    /// Whether it was the last one of the list. In an addition that is the record, with the names.
    pub(super) last: bool,
    step: String,
    problem: Problem,
}

impl Stopped {
    pub(super) fn say(&self, out: &mut dyn Write) -> io::Result<()> {
        writeln!(out, "\nStopped at {}: {}", self.step, self.problem)
    }
}

impl Job<'_> {
    /// What is there, and with which write to begin. `None` if the reader is neither as the backup has it nor as a cut leaves it.
    pub(super) fn begin(&self, out: &mut dyn Write) -> Result<Option<Found>, Problem> {
        if self.esptool.mac()? != self.mac {
            return Err(Problem::Failed("this backup is from another reader".to_owned()));
        }
        writeln!(out, "Comparing the reader with the backup.")?;
        let mut flash = vec![0xFF; self.flash_bytes as usize];
        let mut waiting = waiting(out);
        for range in self.steps.compared() {
            if self.esptool.holds(range.offset(), self.backup.bytes(*range), &mut waiting)? {
                put(&mut flash, *range, self.backup.bytes(*range));
                continue;
            }
            // To read all of it would take minutes, and most of it is the same.
            for piece in pieces(*range, self.flash_bytes) {
                let bytes = self.backup.bytes(piece);
                if self.esptool.holds(piece.offset(), bytes, &mut waiting)? {
                    put(&mut flash, piece, bytes);
                } else {
                    put(&mut flash, piece, &self.esptool.flash(piece)?);
                }
            }
        }
        Ok(self.steps.done(self.backup, &flash).map(|begin| Found { begin, flash }))
    }

    /// Does the writes from `begin` on. `note` gets each step before it is done.
    ///
    /// A failure to print or to note does not end it: that would leave the list half done.
    pub(super) fn go(
        &self,
        writes: &[steps::Write],
        begin: usize,
        note: impl Fn(&str),
        out: &mut dyn Write,
    ) -> Result<(), Stopped> {
        for (i, write) in writes.iter().enumerate().skip(begin) {
            let step = format!("{} of {}, {}", i + 1, writes.len(), words::what(write.part));
            let _ = writeln!(out, "{step}").and_then(|()| out.flush());
            note(&step);
            self.one(write, out).map_err(|problem| Stopped {
                part: write.part,
                last: i + 1 == writes.len(),
                step,
                problem,
            })?;
        }
        Ok(())
    }

    fn one(&self, write: &steps::Write, out: &mut dyn Write) -> Result<(), Problem> {
        let mut waiting = waiting(out);
        if let Some(needs) = &write.needs {
            if !self.esptool.holds(needs.offset, &needs.bytes, &mut waiting)? {
                return Err(Problem::Failed(
                    "a firmware that has to be whole now is not the one of the backup".to_owned(),
                ));
            }
        }
        self.esptool.write(write.offset, &write.bytes, &mut waiting)?;
        if self.esptool.holds(write.offset, &write.bytes, &mut waiting)? {
            return Ok(());
        }
        let range = write.range();
        Err(Problem::Failed(format!(
            "the flash does not hold what was written from {:#x} to {:#x}. If this happens again, the flash may be worn",
            range.start, range.end
        )))
    }
}

/// A range in parts of up to 1 MB.
fn pieces(range: FlashRange, flash_size: u32) -> impl Iterator<Item = FlashRange> {
    const PIECE: u32 = 1 << 20;
    let end = range.offset() + range.length();
    let begins = (range.offset()..end).step_by(PIECE as usize);
    begins.filter_map(move |at| FlashRange::new(at, PIECE.min(end - at), flash_size))
}

/// Leaves the flash as it is if the bytes are not as many as the range has: then the core finds that it differs.
fn put(flash: &mut [u8], range: FlashRange, bytes: &[u8]) {
    let begin = range.offset() as usize;
    if let Some(place) = flash.get_mut(begin..begin + range.length() as usize).filter(|p| p.len() == bytes.len()) {
        place.copy_from_slice(bytes);
    }
}
