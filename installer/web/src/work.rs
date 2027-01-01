//! Leads the page through what a plan writes, after the yes. It has the bytes and the list, so the page can change neither.

use inkswitch_core::lead::{Answer, Ask, Found, Job, Lead, Led, Look, Looked, State, Stopped, Work as Kind};
use inkswitch_core::raw;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::plan::{Plan, What};

/// How often the page tries to write a piece again.
const TRIES: u32 = 3;
/// The most that one `write` has: a whole block of the flash, which it erases at once.
const PIECE: usize = 0x1_0000;

/// What the page does next.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Next {
    /// `word`: the four bytes at the address `offset`. `ready`: nothing, and what follows writes. `compare`: whether the chip's
    /// MD5 of the range is that of [`Work::bytes`]. `read`: the bytes of the range. `write`: that range of the source, erased
    /// first. `stopped`, `done` and `found` are the end.
    pub kind: String,
    /// Where the range begins, or the address.
    pub offset: u32,
    /// How long the range is.
    pub length: u32,
    /// The source of a write. `backup` is the file of the backup, and the range is the same in it. `list` is [`Work::bytes`].
    pub source: Option<String>,
    /// What is written, for the owner.
    pub name: Option<String>,
    /// How often to try a write.
    pub tries: u32,
    /// Which write of the list this is, from 1 on, and 0 for what belongs to none.
    pub number: u32,
    /// How many there are.
    pub of: u32,
    /// How many bytes of this write are done.
    pub done: u32,
    /// How many it has.
    pub all: u32,
    /// Of a stop: `untouched` if this run wrote nothing, `may-not-start`, or `starts`. Of `found`: `untouched` if the reader is as it was before
    /// the list, or `cut`.
    pub state: Option<String>,
    /// Of a stop: why, in the words of the rules.
    pub why: Option<String>,
}

/// How far a piece of work is.
enum Way {
    /// It looks for where to go on.
    Look(Look),
    /// It writes, and compares once more before the first write.
    Lead(Lead),
}

/// A piece of work that is under way.
#[wasm_bindgen]
pub struct Work {
    what: What,
    address: String,
    /// Where the chip has the reader's address, and what it said so far.
    words: [u32; 2],
    heard: Vec<u32>,
    /// The yes, for the writes that follow a look.
    typed: String,
    way: Way,
    answer: Option<Answer>,
    /// What was asked last.
    asked: Option<Next>,
    /// The bytes that the rules asked to compare or to write, for a list. The page gets a write in pieces.
    held: Vec<u8>,
}

#[wasm_bindgen]
impl Plan {
    /// Begins the work. `typed` is the yes of the owner, which on the page is a click. `None` if it is no yes, and then the plan is gone:
    /// the page makes it anew.
    #[must_use]
    pub fn begin(self, typed: &str) -> Option<Work> {
        let lead = |found: &Found| Lead::new(found, typed);
        let nothing = Found { begin: 0, flash: Vec::new() };
        let way = match &self.what {
            // Whatever is on the reader is written over, so there is nothing to look for first but whose reader it is.
            What::Restore { .. } => Way::Lead(lead(&nothing)?),
            // How far the work came is not known yet, but without a yes nothing begins.
            What::GoOn(_) => lead(&nothing).map(|_| Way::Look(Look::default()))?,
            // The backup was just made, and the reader was not let go since. The lead stops if it changed all the same.
            What::SetUp { backup, setup, .. } => Way::Lead(lead(&Found::as_saved(backup.before(), &setup.steps))?),
        };
        self.work(way, typed)
    }

    /// Only looks how far the list of a set-up came, before the owner is asked anything, and writes nothing. The end is `done` if all of it is there, `found` with its state, or `stopped` if the
    /// reader was used since. `None` for any other plan. The plan is gone then.
    #[must_use]
    pub fn look(self) -> Option<Work> {
        let is_list = matches!(self.what, What::GoOn(_));
        is_list.then(|| self.work(Way::Look(Look::default()), ""))?
    }
}

impl Plan {
    fn work(self, way: Way, typed: &str) -> Option<Work> {
        Some(Work {
            words: raw::address_words(self.chip)?.map(|word| word.address()),
            what: self.what,
            address: self.address,
            heard: Vec::new(),
            typed: typed.to_owned(),
            way,
            answer: Some(Answer::Begin),
            asked: None,
            held: Vec::new(),
        })
    }
}

#[wasm_bindgen]
impl Work {
    /// Each range that may be written, as pairs of where it begins and how long it is. The guard is opened with them once.
    #[must_use]
    pub fn ranges(&self) -> Vec<u32> {
        let steps = match &self.what {
            What::Restore { flash, .. } => return vec![0, count(flash.len())],
            What::SetUp { setup, .. } => &setup.steps,
            What::GoOn(kept) => &kept.steps,
        };
        steps.ranges().iter().flat_map(|range| [count(range.start), count(range.len())]).collect()
    }

    /// What comes next. The same one until it is answered, and an end stays the end.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<Next> {
        let is_whole = self.asked.as_ref().is_none_or(|asked| asked.done + asked.length >= asked.all);
        match (&self.answer, &mut self.asked) {
            (Some(Answer::Done), Some(asked)) if asked.kind == "write" && !is_whole => {
                self.answer = None;
                asked.offset += asked.length;
                asked.done += asked.length;
                asked.length = (asked.all - asked.done).min(count(PIECE));
            }
            _ => {
                if let Some(answer) = self.answer.take() {
                    self.ask(answer);
                }
            }
        }
        self.asked.clone()
    }

    /// The bytes to compare with, for the last question, or to write from the source `list`.
    #[must_use]
    pub fn bytes(&self) -> Vec<u8> {
        let Some(asked) = self.asked.as_ref().filter(|asked| ["compare", "write"].contains(&asked.kind.as_str()))
        else {
            return Vec::new();
        };
        let part = |from: &[u8], at: u32| from.get(at as usize..(at + asked.length) as usize).map(<[u8]>::to_vec);
        match &self.what {
            What::Restore { flash, .. } => part(flash, asked.offset),
            What::SetUp { .. } | What::GoOn(_) => part(&self.held, asked.done),
        }
        .unwrap_or_default()
    }

    /// The answer to `word`, or nothing if the chip gave none.
    pub fn word(&mut self, bytes: Option<Vec<u8>>) {
        let Some(asked) = self.asked.as_mut().filter(|asked| asked.kind == "word") else {
            return self.failed("no word was asked for");
        };
        let Some(word) = bytes.and_then(|b| b.try_into().ok()).map(u32::from_le_bytes) else {
            return self.failed("the reader did not give its address");
        };
        self.heard.push(word);
        match self.heard[..] {
            [low, high] => {
                self.heard.clear();
                self.answer = Some(Answer::Address(raw::address([low, high])));
            }
            _ => asked.offset = self.words[1],
        }
    }

    /// The answer to `compare`.
    pub fn holds(&mut self, same: bool) {
        self.answer = Some(Answer::Holds(same));
    }

    /// The answer to `read`.
    pub fn read(&mut self, bytes: Vec<u8>) {
        self.answer = Some(Answer::Bytes(bytes));
    }

    /// The answer to `ready`, and to `write` once the chip's own sum of the whole range was right.
    pub fn done(&mut self) {
        self.answer = Some(Answer::Done);
    }

    /// The answer to any of them if it did not work.
    pub fn failed(&mut self, why: &str) {
        self.answer = Some(Answer::Failed(why.to_owned()));
    }
}

impl Work {
    fn ask(&mut self, answer: Answer) {
        let (work, source) = match &self.what {
            What::Restore { flash, .. } => (Kind::Pieces(flash), "backup"),
            What::SetUp { backup, setup, .. } => (Kind::List(backup.before(), &setup.steps), "list"),
            What::GoOn(kept) => (Kind::List(&kept.before, &kept.steps), "list"),
        };
        let job = Job { address: &self.address, work };
        let (led, place) = match &mut self.way {
            Way::Lead(lead) => (lead.next(&job, answer), lead.place(&job)),
            Way::Look(look) => match look.next(&job, answer) {
                Looked::Ask(ask) => (Led::Ask(ask), None),
                Looked::No(why) => (Led::Stopped(Stopped { at: None, why, state: State::Untouched }), None),
                Looked::Found(found) => match (Lead::new(&found, &self.typed), &self.what) {
                    (Some(lead), _) => {
                        self.way = Way::Lead(lead);
                        return self.ask(Answer::Begin);
                    }
                    // Without a yes this is the end.
                    (None, What::GoOn(kept)) if found.begin < kept.steps.count() => {
                        let is_untouched = found.flash == Found::as_saved(&kept.before, &kept.steps).flash;
                        let state = if is_untouched { "untouched" } else { "cut" };
                        self.asked = Some(Next { state: Some(state.to_owned()), ..plain("found", 0, 0) });
                        return;
                    }
                    (None, _) => (Led::Done, None),
                },
            },
        };
        if let (Led::Ask(Ask::Compare { bytes, .. } | Ask::Write { bytes, .. }), "list") = (&led, source) {
            self.held = bytes.to_vec();
        }
        let mut next = next(&led, self.words[0], source);
        if let Some(place) = place {
            (next.number, next.of) = (count(place.number), count(place.of));
        }
        self.asked = Some(next);
    }
}

fn count(number: usize) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}

fn plain(kind: &str, offset: u32, length: u32) -> Next {
    Next {
        kind: kind.to_owned(),
        offset,
        length,
        source: None,
        name: None,
        tries: 1,
        number: 0,
        of: 0,
        done: 0,
        all: length,
        state: None,
        why: None,
    }
}

fn next(led: &Led, word: u32, source: &str) -> Next {
    match led {
        Led::Ask(Ask::Address) => plain("word", word, 4),
        Led::Ask(Ask::Compare { offset, bytes }) => plain("compare", *offset, count(bytes.len())),
        Led::Ask(Ask::Ready) => plain("ready", 0, 0),
        Led::Ask(Ask::Write { offset, bytes }) => Next {
            source: Some(source.to_owned()),
            name: Some(if source == "backup" { "the backup" } else { "the new list" }.to_owned()),
            tries: TRIES,
            all: count(bytes.len()),
            ..plain("write", *offset, count(bytes.len().min(PIECE)))
        },
        Led::Ask(Ask::Read(range)) => plain("read", range.offset(), range.length()),
        Led::Done => plain("done", 0, 0),
        Led::Stopped(stopped) => {
            let state = match stopped.state {
                State::Untouched => "untouched",
                State::Starts => "starts",
                State::MayNotStart => "may-not-start",
            };
            Next { state: Some(state.to_owned()), why: Some(stopped.why.to_string()), ..plain("stopped", 0, 0) }
        }
    }
}
