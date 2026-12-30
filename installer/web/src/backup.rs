//! Makes the description of a backup, and tells whether a file and a description belong together.

use inkswitch_core::backup::{Description, Hashes};
use inkswitch_core::{raw, FuseRegister, Report};
use wasm_bindgen::prelude::wasm_bindgen;

use crate::check::Question;

/// A new backup of the reader that was checked. It asks the chip for the reader's address, which no other object does. The address goes
/// into the description and nowhere else.
#[wasm_bindgen]
pub struct Backup {
    words: [FuseRegister; 2],
    answers: Vec<Option<u32>>,
    description: Description,
}

#[wasm_bindgen]
impl Backup {
    /// How many bytes the reader's flash has. All of them are the backup.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn size(&self) -> u32 {
        u32::try_from(self.description.hashes.bytes).unwrap_or(0)
    }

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

    /// The text of the description, if these bytes are what the chip has. `chip_md5` is the chip's own, of its whole flash.
    ///
    /// # Errors
    /// Says why this is no backup.
    pub fn description(&self, flash: &[u8], chip_md5: &str) -> Result<String, String> {
        let [Some(low), Some(high)] = self.answers[..] else {
            return Err("the reader did not give its address".to_owned());
        };
        let hashes = Hashes::of(flash);
        if hashes.bytes != self.description.hashes.bytes {
            return Err(format!("it has {} bytes, and the reader has {}", hashes.bytes, self.description.hashes.bytes));
        }
        if hashes.md5 != chip_md5 {
            return Err("the reader's chip has another checksum".to_owned());
        }
        Ok(Description { mac: raw::address([low, high]), hashes, ..self.description.clone() }.to_text())
    }

    /// Whether a file is the backup that this text describes. Gives its MD5, by which the reader's chip can say whether it still has the
    /// same.
    ///
    /// # Errors
    /// Says why not.
    pub fn whole(flash: &[u8], description: &str) -> Result<String, String> {
        let described = Description::parse(description).map_err(|e| e.to_string())?;
        let hashes = Hashes::of(flash);
        described.compare(&hashes).map_err(|e| e.to_string())?;
        Ok(hashes.md5)
    }
}

impl Backup {
    pub(crate) fn of(report: &Report, chip: u32, revision: String, size: u32, tool: &str, date: &str) -> Option<Self> {
        let hashes = Hashes { bytes: size.into(), sha256: String::new(), md5: String::new() };
        let description = Description {
            model: report.model.clone()?,
            chip: report.chip.clone()?,
            revision,
            mac: String::new(),
            date: date.to_owned(),
            esptool: tool.to_owned(),
            hashes,
        };
        Some(Self { words: raw::address_words(chip)?, answers: Vec::new(), description })
    }
}
