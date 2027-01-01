//! A list of writes that can be cut anywhere, and where a later run goes on with it.
use std::ops::Range;

use crate::backup::Before;
use crate::bytes::padded;
use crate::chip::FlashRange;

pub(crate) const SECTOR: usize = 4096;

/// Bytes and their place in the flash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece {
    /// Where they begin.
    pub offset: u32,
    /// What they are.
    pub bytes: Vec<u8>,
}

/// A part of the flash that inkswitch writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// A firmware, into the first or the second slot of the new table.
    Firmware(u8),
    /// The entry that says which slot starts, and that slot.
    Choice(u8),
    /// The menu app.
    Menu,
    /// inkswitch's record.
    Record,
    /// The loader.
    Loader,
    /// The partition table.
    Table,
    /// The first sector of a place where a firmware was. What is left there is no image any more.
    Old,
    /// The places of the menu app and the record, emptied.
    Rest,
}

/// One write. It begins on a flash sector and fills whole ones.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Write {
    /// What it is.
    pub part: Part,
    /// Where it begins.
    pub offset: u32,
    /// What the flash holds there afterwards.
    pub bytes: Vec<u8>,
    /// What the flash has to hold before this, because nothing else starts from here on, or because it is copied.
    pub needs: Option<Piece>,
}

impl Write {
    /// Fills the last sector up.
    pub(crate) fn new(part: Part, offset: u32, bytes: Vec<u8>) -> Self {
        Self { part, offset, bytes: padded(bytes, SECTOR), needs: None }
    }

    /// The part of the flash that it fills.
    #[must_use]
    pub fn range(&self) -> Range<usize> {
        let begin = self.offset as usize;
        begin..begin + self.bytes.len()
    }

    /// Does what a chip does with it, to a flash in memory.
    ///
    /// Leaves the flash as it is if the write does not fit into it, which no write of a plan does.
    pub fn apply(&self, flash: &mut [u8]) {
        if let Some(place) = flash.get_mut(self.range()) {
            place.copy_from_slice(&self.bytes);
        }
    }
}

/// The writes of a command, and what of the flash says how far they came.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Steps {
    writes: Vec<Write>,
    compared: Vec<FlashRange>,
    /// What the menu app may change in the middle. It counts only once everything else is done.
    loose: Range<usize>,
    /// The first write after which it may have.
    loose_from: usize,
    /// Before this write no firmware starts, wherever it is cut.
    nothing_until: usize,
}

impl Steps {
    /// `None` if a write would touch anything outside of what is compared.
    pub(crate) fn new(writes: Vec<Write>, compared: Vec<FlashRange>, loose: Range<usize>) -> Option<Self> {
        let inside = |w: &Write| {
            let range = w.range();
            let shared = |r: &FlashRange| {
                let end = (r.offset() + r.length()) as usize;
                range.end.min(end).saturating_sub(range.start.max(r.offset() as usize))
            };
            compared.iter().map(shared).sum::<usize>() == range.len()
        };
        writes.iter().all(inside).then_some(Self { writes, compared, loose, loose_from: 0, nothing_until: 0 })
    }

    /// For a reader on which nothing starts now: a cut before this write, from 0 on, leaves it like that.
    pub(crate) fn nothing_until(self, write: usize) -> Self {
        Self { nothing_until: write, ..self }
    }

    /// For a list that brings the menu app: only from this write on it may have changed anything.
    pub(crate) fn loose_from(self, write: usize) -> Self {
        Self { loose_from: write, ..self }
    }

    /// What it knows beside the writes and the ranges: the loose range, and the writes of [`Self::loose_from`] and [`Self::nothing_until`].
    pub(crate) fn rest(&self) -> (Range<usize>, usize, usize) {
        (self.loose.clone(), self.loose_from, self.nothing_until)
    }

    /// Whether nothing starts after a cut in this write because nothing did before.
    pub(crate) fn is_nothing_yet(&self, write: usize) -> bool {
        write < self.nothing_until
    }

    /// Without the yes. Only for what asks for it itself, or writes nothing.
    pub(crate) fn all(&self) -> &[Write] {
        &self.writes
    }

    /// The writes, in their order, for what the owner typed after they saw the plan. `None` if it is no yes.
    #[must_use]
    pub fn writes(&self, typed: &str) -> Option<&[Write]> {
        is_yes(typed).then_some(self.writes.as_slice())
    }

    /// What is written, in that order.
    pub fn parts(&self) -> impl Iterator<Item = Part> + '_ {
        self.writes.iter().map(|w| w.part)
    }

    /// How many writes there are.
    #[must_use]
    pub fn count(&self) -> usize {
        self.writes.len()
    }

    /// Does all of them to a flash in memory: what a reader has in the end.
    pub fn apply(&self, flash: &mut [u8]) {
        self.writes.iter().for_each(|write| write.apply(flash));
    }

    /// The ranges that are written, joined where they touch, in their order in the flash. Nothing between two of them is written.
    #[must_use]
    pub fn ranges(&self) -> Vec<Range<usize>> {
        let mut all: Vec<Range<usize>> = self.writes.iter().map(Write::range).collect();
        all.sort_by_key(|range| range.start);
        let mut joined: Vec<Range<usize>> = Vec::new();
        for range in all {
            match joined.last_mut() {
                Some(last) if range.start <= last.end => last.end = last.end.max(range.end),
                _ => joined.push(range),
            }
        }
        joined
    }

    /// The ranges that [`Steps::done`] looks at: all that the writes touch. nvs, littlefs and coredump are not in them,
    /// because a firmware may have changed its own partitions since the backup.
    #[must_use]
    pub fn compared(&self) -> &[FlashRange] {
        &self.compared
    }

    /// Where to go on: how many writes are done already. 0 for a reader that is as it was before, and `None` for one
    /// that is neither that nor what a cut of this very list leaves: then somebody else wrote to it since.
    ///
    /// `reader` is as long as the flash, and only its bytes in [`Steps::compared`] count.
    #[must_use]
    pub fn done(&self, before: &Before, reader: &[u8]) -> Option<usize> {
        if reader.len() != before.flash().len() {
            return None;
        }
        let all: Vec<Range<usize>> =
            self.compared.iter().map(|r| r.offset() as usize..(r.offset() + r.length()) as usize).collect();
        let firm: Vec<Range<usize>> = all.iter().flat_map(|r| without(r, &self.loose)).collect();
        // A write that was cut leaves anything in its own place, and the rest as it was before it.
        let mut flash = before.flash().to_vec();
        let (mut exact, mut found) = (None, None);
        for (i, write) in self.writes.iter().enumerate() {
            let but = write.range();
            let is_so = |ranges: &[Range<usize>]| {
                ranges.iter().flat_map(|r| without(r, &but)).all(|p| flash.get(p.clone()) == reader.get(p))
            };
            if is_so(&all) {
                exact = Some(i);
            } else if i >= self.loose_from && is_so(&firm) {
                found = Some(i);
            }
            write.apply(&mut flash);
        }
        if all.iter().all(|r| flash.get(r.clone()) == reader.get(r.clone())) {
            Some(self.writes.len())
        } else {
            // Without the loose range a write of it alone would seem done already. So what fits with it counts first.
            exact.or(found)
        }
    }
}

/// What of a range is before and after another one.
fn without(range: &Range<usize>, but: &Range<usize>) -> [Range<usize>; 2] {
    let left = range.start..range.end.min(but.start).max(range.start);
    let right = range.start.max(but.end).min(range.end)..range.end;
    [left, right]
}

/// Whether what the owner typed is the yes that a write needs.
#[must_use]
pub fn is_yes(typed: &str) -> bool {
    typed.trim().eq_ignore_ascii_case("yes")
}
