//! Leads the page through a restore, after the typed yes. It has the bytes and the list, so the page can change neither.

use inkswitch_core::lead::{Answer, Ask, Found, Job, Lead, Led, State, Work as Kind};
use inkswitch_core::raw;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::plan::Plan;

/// How often the page tries to write a piece again.
const TRIES: u32 = 3;

/// What the page does next.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Next {
    /// `word`: the four bytes at the address `offset`. `ready`: nothing, and what follows writes. `compare`: whether the chip's
    /// MD5 of the range is that of [`Work::bytes`]. `write`: that range of the source, erased first. `stopped` and `done` are the end.
    pub kind: String,
    /// Where the range begins, or the address.
    pub offset: u32,
    /// How long the range is.
    pub length: u32,
    /// The source of a write. There is one, the file of the backup.
    pub source: Option<String>,
    /// What is written, for the owner.
    pub name: Option<String>,
    /// How often to try a write.
    pub tries: u32,
    /// Which piece this is, from 1 on, and 0 for what belongs to none.
    pub number: u32,
    /// How many there are.
    pub of: u32,
    /// Of a stop: `untouched` if this run wrote nothing, `may-not-start`, or `starts`. The page restarts a reader only after the first.
    pub state: Option<String>,
    /// Of a stop: why, in the words of the rules.
    pub why: Option<String>,
}

/// A piece of work that is under way.
#[wasm_bindgen]
pub struct Work {
    flash: Vec<u8>,
    address: String,
    /// Where the chip has the reader's address, and what it said so far.
    words: [u32; 2],
    heard: Vec<u32>,
    lead: Lead,
    answer: Option<Answer>,
    /// What was asked last.
    asked: Option<Next>,
}

#[wasm_bindgen]
impl Plan {
    /// Begins the work. `typed` is what the owner typed after they saw the plan. `None` if it is no yes, and then the plan is gone:
    /// the page makes it anew.
    #[must_use]
    pub fn begin(self, typed: &str) -> Option<Work> {
        let words = raw::address_words(self.chip)?.map(|word| word.address());
        // Whatever is on the reader is written over, so there is nothing to look for first but whose reader it is.
        let lead = Lead::new(&Found { begin: 0, flash: Vec::new() }, typed)?;
        let Self { flash, description, .. } = self;
        Some(Work {
            flash,
            address: description.mac,
            words,
            heard: Vec::new(),
            lead,
            answer: Some(Answer::Begin),
            asked: None,
        })
    }
}

#[wasm_bindgen]
impl Work {
    /// Each range that may be written, as pairs of where it begins and how long it is. The guard is opened with them once.
    #[must_use]
    pub fn ranges(&self) -> Vec<u32> {
        vec![0, u32::try_from(self.flash.len()).unwrap_or(0)]
    }

    /// What comes next. The same one until it is answered, and an end stays the end.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<Next> {
        if let Some(answer) = self.answer.take() {
            let job = Job { address: &self.address, work: Kind::Pieces(&self.flash) };
            let led = self.lead.next(&job, answer);
            let place = self.lead.place(&job).map(|p| (count(p.number), count(p.of)));
            self.asked = Some(next(&led, place, self.words[0]));
        }
        self.asked.clone()
    }

    /// The bytes to compare with, for the last question.
    #[must_use]
    pub fn bytes(&self) -> Vec<u8> {
        let asked = self.asked.as_ref().filter(|asked| asked.kind == "compare");
        let range = asked.map(|asked| asked.offset as usize..(asked.offset + asked.length) as usize);
        range.and_then(|range| self.flash.get(range)).unwrap_or_default().to_vec()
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

    /// The answer to `ready`, and to `write` once the chip's own sum of the whole range was right.
    pub fn done(&mut self) {
        self.answer = Some(Answer::Done);
    }

    /// The answer to any of them if it did not work.
    pub fn failed(&mut self, why: &str) {
        self.answer = Some(Answer::Failed(why.to_owned()));
    }
}

fn count(number: usize) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}

fn next(led: &Led, place: Option<(u32, u32)>, word: u32) -> Next {
    let (number, of) = place.unwrap_or_default();
    let plain = |kind: &str, offset, length| Next {
        kind: kind.to_owned(),
        offset,
        length,
        source: None,
        name: None,
        tries: 1,
        number,
        of,
        state: None,
        why: None,
    };
    match led {
        Led::Ask(Ask::Address) => plain("word", word, 4),
        Led::Ask(Ask::Compare { offset, bytes }) => plain("compare", *offset, count(bytes.len())),
        Led::Ask(Ask::Ready) => plain("ready", 0, 0),
        Led::Ask(Ask::Write { offset, bytes }) => Next {
            source: Some("backup".to_owned()),
            name: Some("the backup".to_owned()),
            tries: TRIES,
            ..plain("write", *offset, count(bytes.len()))
        },
        // A restore reads nothing. If it ever did, the page would not know this and end.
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
