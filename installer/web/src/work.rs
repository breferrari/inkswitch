//! Leads the page through what a plan writes, after the typed yes. It has the bytes and the list, so the page can change neither.

use inkswitch_core::lead::{Answer, Ask, Found, Job, Lead, Led, Work as Kind};
use wasm_bindgen::prelude::wasm_bindgen;

use crate::asking::{count, Asking, Next, PIECE};
use crate::plan::{Plan, What};

/// A piece of work that is under way.
#[wasm_bindgen]
pub struct Work {
    what: What,
    address: String,
    asking: Asking,
    lead: Lead,
    /// Whether nothing was ever written to the reader if this run writes nothing.
    is_as_saved: bool,
    /// The bytes that the rules asked to compare or to write, for a list. The page gets a write in pieces.
    held: Vec<u8>,
}

#[wasm_bindgen]
impl Plan {
    /// Begins the work. `typed` is what the owner typed after they saw the plan. `None` if it is no yes, and then the plan is gone:
    /// the page makes it anew.
    #[must_use]
    pub fn begin(self, typed: &str) -> Option<Work> {
        let asking = Asking::new(self.chip)?;
        let (lead, is_as_saved) = match &self.what {
            // Whatever is on the reader is written over, so there is nothing to look for first but whose reader it is. An earlier
            // restore may have been cut off, and nobody can see that.
            What::Restore { .. } => (Lead::new(&Found { begin: 0, flash: Vec::new() }, typed)?, false),
            What::SetUp { found: Some(found), .. } => (Lead::new(found, typed)?, false),
            // The backup was just made, and the reader was not let go since. The lead stops if it changed all the same.
            What::SetUp { backup, setup, .. } => (Lead::new(&Found::as_saved(backup, &setup.steps), typed)?, true),
        };
        Some(Work { what: self.what, address: self.description.mac, asking, lead, is_as_saved, held: Vec::new() })
    }
}

#[wasm_bindgen]
impl Work {
    /// Each range that may be written, as pairs of where it begins and how long it is. The guard is opened with them once.
    #[must_use]
    pub fn ranges(&self) -> Vec<u32> {
        match &self.what {
            What::Restore { flash, .. } => vec![0, count(flash.len())],
            What::SetUp { setup, .. } => {
                setup.steps.ranges().iter().flat_map(|range| [count(range.start), count(range.len())]).collect()
            }
        }
    }

    /// What comes next. The same one until it is answered, and an end stays the end.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<Next> {
        let is_whole = self.asking.asked.as_ref().is_none_or(|asked| asked.done + asked.length >= asked.all);
        match (&self.asking.answer, &mut self.asking.asked) {
            (Some(Answer::Done), Some(asked)) if asked.kind == "write" && !is_whole => {
                self.asking.answer = None;
                asked.offset += asked.length;
                asked.done += asked.length;
                asked.length = (asked.all - asked.done).min(count(PIECE));
            }
            _ => {
                if let Some(answer) = self.asking.answer.take() {
                    self.ask(answer);
                }
            }
        }
        self.asking.asked.clone()
    }

    /// The bytes to compare with, for the last question, or to write from the source `list`.
    #[must_use]
    pub fn bytes(&self) -> Vec<u8> {
        let Some(asked) =
            self.asking.asked.as_ref().filter(|asked| ["compare", "write"].contains(&asked.kind.as_str()))
        else {
            return Vec::new();
        };
        let part = |from: &[u8], at: u32| from.get(at as usize..(at + asked.length) as usize).map(<[u8]>::to_vec);
        match &self.what {
            What::Restore { flash, .. } => part(flash, asked.offset),
            What::SetUp { .. } => part(&self.held, asked.done),
        }
        .unwrap_or_default()
    }

    /// The answer to `word`, or nothing if the chip gave none.
    pub fn word(&mut self, bytes: Option<Vec<u8>>) {
        self.asking.word(bytes);
    }

    /// The answer to `compare`.
    pub fn holds(&mut self, same: bool) {
        self.asking.answer = Some(Answer::Holds(same));
    }

    /// The answer to `read`.
    pub fn read(&mut self, bytes: Vec<u8>) {
        self.asking.answer = Some(Answer::Bytes(bytes));
    }

    /// The answer to `ready`, and to `write` once the chip's own sum of the whole range was right.
    pub fn done(&mut self) {
        self.asking.answer = Some(Answer::Done);
    }

    /// The answer to any of them if it did not work.
    pub fn failed(&mut self, why: &str) {
        self.asking.failed(why);
    }
}

impl Work {
    fn ask(&mut self, answer: Answer) {
        let (work, source) = match &self.what {
            What::Restore { flash, .. } => (Kind::Pieces(flash), "backup"),
            What::SetUp { backup, setup, .. } => (Kind::List(backup, &setup.steps), "list"),
        };
        let job = Job { address: &self.address, work };
        let led = self.lead.next(&job, answer);
        if let (Led::Ask(Ask::Compare { bytes, .. } | Ask::Write { bytes, .. }), "list") = (&led, source) {
            self.held = bytes.to_vec();
        }
        let place = self.lead.place(&job);
        let mut next = match &led {
            Led::Ask(ask) => self.asking.put(ask, source),
            Led::Done => Next::done(),
            Led::Stopped(stopped) => Next::stopped(stopped, self.is_as_saved),
        };
        if let Some(place) = place {
            (next.number, next.of) = (count(place.number), count(place.of));
        }
        self.asking.asked = Some(next);
    }
}
