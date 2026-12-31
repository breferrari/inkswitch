//! Whose a backup is: compares the address in its description with that of the connected reader.

use inkswitch_core::backup::Description;
use inkswitch_core::{raw, FuseRegister};
use wasm_bindgen::prelude::wasm_bindgen;

use crate::check::Question;

/// The address of the connected reader. It is asked for when a backup is made, when the kept ones are listed, and before a
/// write. It is never given out.
#[wasm_bindgen]
pub struct Owner {
    words: [FuseRegister; 2],
    answers: Vec<Option<u32>>,
}

#[wasm_bindgen]
impl Owner {
    /// The next question, as in [`crate::Check`].
    #[allow(clippy::should_implement_trait)]
    #[must_use]
    pub fn next(&self) -> Option<Question> {
        let word = self.words.get(self.answers.len())?;
        Some(Question { kind: "word".to_owned(), offset: word.address(), length: 4, slot: None })
    }

    /// The answer to it, or nothing if the chip gave none.
    pub fn answer(&mut self, bytes: Option<Vec<u8>>) {
        if self.next().is_some() {
            self.answers.push(bytes.and_then(|b| b.try_into().ok()).map(u32::from_le_bytes));
        }
    }

    /// Whether the backup with this description is from another reader. `None` if that cannot be told.
    #[must_use]
    pub fn is_another(&self, description: &str) -> Option<bool> {
        Some(Description::parse(description).ok()?.mac != self.address()?)
    }
}

impl Owner {
    pub(crate) fn of(chip: u32) -> Option<Self> {
        Some(Self { words: raw::address_words(chip)?, answers: Vec::new() })
    }

    pub(crate) fn address(&self) -> Option<String> {
        let [Some(low), Some(high)] = self.answers[..] else { return None };
        Some(raw::address([low, high]))
    }
}
