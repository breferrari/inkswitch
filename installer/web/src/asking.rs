//! What the page is asked, and what it answers: the same for a look at a reader and for the work on it.

use inkswitch_core::lead::{Answer, Ask, State, Stopped};
use inkswitch_core::raw;
use wasm_bindgen::prelude::wasm_bindgen;

/// How often the page tries to write a piece again.
const TRIES: u32 = 3;
/// The most that one `write` has: a whole block of the flash, which it erases at once.
pub(crate) const PIECE: usize = 0x1_0000;

/// What the page does next.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Next {
    /// `word`: the four bytes at the address `offset`. `ready`: nothing, and what follows writes. `compare`: whether the chip's
    /// MD5 of the range is that of [`Work::bytes`]. `read`: the bytes of the range. `write`: that range of the source, erased
    /// first. `stopped` and `done` are the end.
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
    /// Of a stop: `untouched` if this run wrote nothing, `may-not-start`, or `starts`.
    pub state: Option<String>,
    /// Of a stop: why, in the words of the rules.
    pub why: Option<String>,
    /// Of an end: whether the reader may be told to restart.
    pub restarts: bool,
}

impl Next {
    fn plain(kind: &str, offset: u32, length: u32) -> Self {
        Self {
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
            restarts: false,
        }
    }

    pub(crate) fn done() -> Self {
        Self { restarts: true, ..Self::plain("done", 0, 0) }
    }

    /// `is_as_saved` is whether nothing was ever written to a reader of which this run says that it wrote nothing.
    pub(crate) fn stopped(stopped: &Stopped, is_as_saved: bool) -> Self {
        let state = match stopped.state {
            State::Untouched => "untouched",
            State::Starts => "starts",
            State::MayNotStart => "may-not-start",
        };
        let restarts = is_as_saved && stopped.state == State::Untouched;
        Self {
            state: Some(state.to_owned()),
            why: Some(stopped.why.to_string()),
            restarts,
            ..Self::plain("stopped", 0, 0)
        }
    }
}

/// One question and its answer at a time.
pub(crate) struct Asking {
    /// Where the chip has the reader's address, and what it said so far.
    words: [u32; 2],
    heard: Vec<u32>,
    pub(crate) answer: Option<Answer>,
    /// What was asked last.
    pub(crate) asked: Option<Next>,
}

impl Asking {
    /// `chip` is the number of the chip. `None` if nobody knows where it has its address.
    pub(crate) fn new(chip: u32) -> Option<Self> {
        let words = raw::address_words(chip)?.map(|word| word.address());
        Some(Self { words, heard: Vec::new(), answer: Some(Answer::Begin), asked: None })
    }

    /// A question of the rules, as the page gets it.
    pub(crate) fn put(&self, ask: &Ask, source: &str) -> Next {
        match ask {
            Ask::Address => Next::plain("word", self.words[0], 4),
            Ask::Compare { offset, bytes } => Next::plain("compare", *offset, count(bytes.len())),
            Ask::Ready => Next::plain("ready", 0, 0),
            Ask::Write { offset, bytes } => Next {
                source: Some(source.to_owned()),
                name: Some(if source == "backup" { "the backup" } else { "the new list" }.to_owned()),
                tries: TRIES,
                all: count(bytes.len()),
                ..Next::plain("write", *offset, count(bytes.len().min(PIECE)))
            },
            Ask::Read(range) => Next::plain("read", range.offset(), range.length()),
        }
    }

    pub(crate) fn word(&mut self, bytes: Option<Vec<u8>>) {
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

    pub(crate) fn failed(&mut self, why: &str) {
        self.answer = Some(Answer::Failed(why.to_owned()));
    }
}

pub(crate) fn count(number: usize) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}
