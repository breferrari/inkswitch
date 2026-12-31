//! Leads through the writes, after the typed yes.

use sha2::{Digest, Sha256};

use super::stop::state;
use super::{Answer, Ask, Found, Job, Look, Looked, Place, State, Stopped, Why, Work, PIECE};
use crate::steps::{is_yes, Part, Piece};

/// What comes next in a [`Lead`].
#[derive(Debug, PartialEq, Eq)]
pub enum Led<'a> {
    /// This has to be answered.
    Ask(Ask<'a>),
    /// The end: the reader has all of it, and the chip said so.
    Done,
    /// The end: it stopped before that.
    Stopped(Stopped),
}

/// What was asked last. The numbers are those of the writes, from 0 on.
enum At {
    Look(Look),
    Ready,
    Needs(usize),
    /// Whether a piece is there already.
    There(usize),
    Write(usize),
    Compare(usize),
    /// All pieces, after the last one.
    All,
    /// How it ended: `None` if all is written.
    End(Option<Stopped>),
}

/// Goes through the writes. There is none without the yes.
pub struct Lead {
    begin: usize,
    /// The SHA-256 of what the look found. The flash itself would be there twice.
    seen: [u8; 32],
    /// Whether a write was asked for.
    wrote: bool,
    at: At,
}

impl Lead {
    /// `typed` is what the owner typed after they saw what is written. `None` if it is no yes.
    #[must_use]
    pub fn new(found: &Found, typed: &str) -> Option<Self> {
        is_yes(typed).then(|| Self {
            begin: found.begin,
            seen: seen(found),
            wrote: false,
            at: At::Look(Look::default()),
        })
    }

    /// The write that the last question belongs to. `None` before the first one and after the end.
    #[must_use]
    pub fn place(&self, job: &Job) -> Option<Place> {
        let (At::Needs(i) | At::There(i) | At::Write(i) | At::Compare(i)) = self.at else { return None };
        place(job, i)
    }

    /// Takes the answer to the last question, and gives the next one or the end. Called after the end, it gives the same
    /// end again.
    pub fn next<'a>(&mut self, job: &Job<'a>, answer: Answer) -> Led<'a> {
        let place = self.place(job);
        let end = match &self.at {
            At::End(end) => end.clone(),
            _ => match self.take(job, answer) {
                Ok(Some(ask)) => return Led::Ask(ask),
                Ok(None) => None,
                Err(why) => {
                    let state = match (job.work, place) {
                        (Work::Pieces(_), _) if self.wrote => State::MayNotStart,
                        (Work::Pieces(_), _) | (_, None) => State::Untouched,
                        (_, Some(at)) => state(at.part, job.is_nothing_yet(at.number - 1)),
                    };
                    Some(Stopped { at: place, why, state })
                }
            },
        };
        self.at = At::End(end.clone());
        end.map_or(Led::Done, Led::Stopped)
    }

    fn take<'a>(&mut self, job: &Job<'a>, answer: Answer) -> Result<Option<Ask<'a>>, Why> {
        match (&mut self.at, answer) {
            // The question may have stood there for hours, and the reader may have run or be another one since.
            (At::Look(look), answer) => match look.next(job, answer) {
                Looked::Ask(ask) => Ok(Some(ask)),
                Looked::Found(found) if found.begin == self.begin && seen(&found) == self.seen => {
                    self.at = At::Ready;
                    Ok(Some(Ask::Ready))
                }
                Looked::Found(_) => Err(Why::Changed),
                Looked::No(why) => Err(why),
            },
            (At::Ready, Answer::Done) => Ok(self.start(job, self.begin)),
            (At::Needs(i), Answer::Holds(true)) => {
                let i = *i;
                Ok(self.write(job, i))
            }
            (At::Needs(_), Answer::Holds(false)) => Err(Why::NotWhole),
            (At::There(i), Answer::Holds(true)) => {
                let i = *i + 1;
                Ok(self.start(job, i))
            }
            (At::There(i), Answer::Holds(false)) => {
                let i = *i;
                Ok(self.write(job, i))
            }
            (At::All, Answer::Holds(true)) => Ok(None),
            (At::All, Answer::Holds(false)) => Err(Why::Changed),
            (At::Write(i), Answer::Done) => {
                let i = *i;
                self.at = At::Compare(i);
                Ok(job.write(i).map(|w| Ask::Compare { offset: w.offset, bytes: w.bytes }))
            }
            (At::Compare(i), Answer::Holds(true)) => {
                let i = *i + 1;
                Ok(self.start(job, i))
            }
            (At::Compare(i), Answer::Holds(false)) => Err(job.write(*i).map_or(Why::Neither, |w| {
                let begin = w.offset as usize;
                Why::NotWritten(begin..begin + w.bytes.len())
            })),
            (_, answer) => Err(Why::of(answer)),
        }
    }

    /// Begins with a write: first what has to be whole before it. `None` after the last one.
    fn start<'a>(&mut self, job: &Job<'a>, i: usize) -> Option<Ask<'a>> {
        if let Work::Pieces(all) = job.work {
            let Some(piece) = job.write(i) else {
                self.at = At::All;
                return Some(Ask::Compare { offset: 0, bytes: all });
            };
            self.at = At::There(i);
            return Some(Ask::Compare { offset: piece.offset, bytes: piece.bytes });
        }
        let Some(needs) = job.write(i)?.needs else { return self.write(job, i) };
        self.at = At::Needs(i);
        Some(Ask::Compare { offset: needs.offset, bytes: &needs.bytes })
    }

    fn write<'a>(&mut self, job: &Job<'a>, i: usize) -> Option<Ask<'a>> {
        let write = job.write(i)?;
        self.at = At::Write(i);
        self.wrote = true;
        Some(Ask::Write { offset: write.offset, bytes: write.bytes })
    }
}

/// One write of a [`Job`].
struct Write<'a> {
    part: Option<Part>,
    offset: u32,
    bytes: &'a [u8],
    needs: Option<&'a Piece>,
}

impl<'a> Job<'a> {
    fn write(&self, i: usize) -> Option<Write<'a>> {
        match self.work {
            Work::List(_, steps) => {
                let write = steps.all().get(i)?;
                let (offset, bytes) = (write.offset, write.bytes.as_slice());
                Some(Write { part: Some(write.part), offset, bytes, needs: write.needs.as_ref() })
            }
            Work::Pieces(bytes) => {
                let bytes = bytes.chunks(PIECE).nth(i)?;
                Some(Write { part: None, offset: u32::try_from(i * PIECE).ok()?, bytes, needs: None })
            }
            Work::Whole(bytes) => (i == 0).then_some(Write { part: None, offset: 0, bytes, needs: None }),
        }
    }

    fn count(&self) -> usize {
        match self.work {
            Work::List(_, steps) => steps.count(),
            Work::Whole(_) => 1,
            Work::Pieces(bytes) => bytes.len().div_ceil(PIECE),
        }
    }

    fn is_nothing_yet(&self, i: usize) -> bool {
        matches!(self.work, Work::List(_, steps) if steps.is_nothing_yet(i))
    }
}

fn seen(found: &Found) -> [u8; 32] {
    Sha256::digest(&found.flash).into()
}

fn place(job: &Job, i: usize) -> Option<Place> {
    job.write(i).map(|write| Place { part: write.part, number: i + 1, of: job.count() })
}
