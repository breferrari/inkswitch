//! Holds what the projects released, to tell a firmware that was made for another model.

use inkswitch_core::releases::{Firmware, Offered};
use wasm_bindgen::prelude::wasm_bindgen;

use crate::data;

/// The lists of releases, as the page got them. For one picked model.
#[wasm_bindgen]
pub struct Lists {
    model: String,
    all: Vec<(Firmware, Vec<Offered>)>,
}

#[wasm_bindgen]
impl Lists {
    /// Without a file yet.
    ///
    /// # Errors
    /// If the data does not fit. A test holds that it does.
    #[wasm_bindgen(constructor)]
    pub fn new(brand: &str, name: &str) -> Result<Lists, String> {
        let all = data::firmwares()?.into_iter().filter(|f| f.list.is_some()).map(|f| (f, Vec::new())).collect();
        Ok(Self { model: format!("{brand} {name}"), all })
    }

    /// The repositories whose releases to ask GitHub for.
    #[must_use]
    pub fn wanted(&self) -> Vec<String> {
        self.all.iter().filter_map(|(firmware, _)| firmware.list.clone()).collect()
    }

    /// Takes one file of a release. `digest` is GitHub's, such as `sha256:` and 64 digits. A file without one tells nothing
    /// and is left out.
    pub fn add(&mut self, repository: &str, release: &str, name: &str, size: f64, digest: &str) {
        let of = self.all.iter_mut().find(|(firmware, _)| firmware.list.as_deref() == Some(repository));
        let sum = digest.strip_prefix("sha256:").and_then(sum);
        // A size is a whole number and far below what a float holds.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        if let (Some((_, files)), Some(sha256), true) = (of, sum, size >= 0.0 && size.fract() == 0.0) {
            files.push(Offered { release: release.to_owned(), name: name.to_owned(), size: size as u64, sha256 });
        }
    }

    /// Whether any file is as long as this. Only then is it worth reading a slot.
    #[must_use]
    pub fn has_length(&self, length: u32) -> bool {
        self.all.iter().any(|(_, files)| files.iter().any(|file| file.size == u64::from(length)))
    }

    /// The name of the file with this SHA-256, if it was released for another model than the picked one.
    #[must_use]
    pub fn for_another(&self, sha256: &[u8]) -> Option<String> {
        let sum = sha256.try_into().ok()?;
        self.all.iter().find_map(|(firmware, files)| Some(firmware.for_another(&self.model, files, &sum)?.name.clone()))
    }
}

fn sum(text: &str) -> Option<[u8; 32]> {
    let mut out = [0; 32];
    let digits = text.len() == 64 && text.bytes().all(|b| b.is_ascii_hexdigit());
    for (i, byte) in out.iter_mut().enumerate().filter(|_| digits) {
        *byte = u8::from_str_radix(text.get(2 * i..2 * i + 2)?, 16).ok()?;
    }
    digits.then_some(out)
}
