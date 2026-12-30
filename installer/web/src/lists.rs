//! Holds what the projects released: which file is the newest, which one the owner gave, and which was made for another model.

use inkswitch_core::picked::{compare, Compared};
use inkswitch_core::releases::{Firmware, Offered, Source};
use wasm_bindgen::prelude::wasm_bindgen;

use crate::data;
use crate::file::File;

/// The lists of releases, as the page got them. For one picked model.
#[wasm_bindgen]
pub struct Lists {
    model: String,
    /// Each firmware for this model, and its list once that came.
    all: Vec<(Firmware, Option<Vec<Offered>>)>,
}

/// The newest file of a project.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug, Clone, PartialEq)]
pub struct Offer {
    /// Its version, as the project calls the release.
    pub version: String,
    /// Its length.
    pub size: f64,
    /// Where it is. `None` if its name is not a plain one.
    pub address: Option<String>,
}

/// What a file is by its checksum.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Whose {
    /// The name of the firmware.
    pub firmware: String,
    /// The version that the project's list gives it.
    pub version: Option<String>,
}

#[wasm_bindgen]
impl Lists {
    /// Without a file yet.
    ///
    /// # Errors
    /// If the data does not fit. A test holds that it does.
    #[wasm_bindgen(constructor)]
    pub fn new(brand: &str, name: &str) -> Result<Lists, String> {
        let model = format!("{brand} {name}");
        let is_for = |firmware: &Firmware| firmware.files.iter().any(|(of, _)| *of == model);
        let all = data::firmwares()?.into_iter().filter(is_for).map(|f| (f, None)).collect();
        Ok(Self { model, all })
    }

    /// The repositories whose releases to ask GitHub for: those whose list did not come yet.
    #[must_use]
    pub fn wanted(&self) -> Vec<String> {
        self.all.iter().filter(|(_, files)| files.is_none()).filter_map(|(firmware, _)| firmware.list.clone()).collect()
    }

    /// Says that the list of this repository came. Its files follow, if there are any.
    pub fn came(&mut self, repository: &str) {
        for (_, files) in self.all.iter_mut().filter(|(firmware, _)| firmware.list.as_deref() == Some(repository)) {
            files.get_or_insert_default();
        }
    }

    /// Takes one file of a release. `digest` is GitHub's, such as `sha256:` and 64 digits. A file without one tells nothing
    /// and is left out.
    pub fn add(&mut self, repository: &str, release: &str, name: &str, size: f64, digest: &str) {
        let of = self.all.iter_mut().find(|(firmware, _)| firmware.list.as_deref() == Some(repository));
        let sum = digest.strip_prefix("sha256:").and_then(sum);
        // A size is a whole number and far below what a float holds.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        if let (Some((_, Some(files))), Some(sha256), true) = (of, sum, size >= 0.0 && size.fract() == 0.0) {
            files.push(Offered { release: release.to_owned(), name: name.to_owned(), size: size as u64, sha256 });
        }
    }

    /// The name of the file with this SHA-256, if it was released for another model than the picked one.
    #[must_use]
    pub fn for_another(&self, sha256: &[u8]) -> Option<String> {
        let sum = sha256.try_into().ok()?;
        let of = |(firmware, files): &(Firmware, Option<Vec<Offered>>)| {
            Some(firmware.for_another(&self.model, files.as_ref()?, &sum)?.name.clone())
        };
        self.all.iter().find_map(of)
    }

    /// The names of the firmwares that there are for this model, in the order of the data.
    #[must_use]
    pub fn names(&self) -> Vec<String> {
        self.all.iter().map(|(firmware, _)| firmware.name.clone()).collect()
    }

    /// The newest file of this firmware. `None` without a list.
    #[must_use]
    pub fn newest(&self, name: &str) -> Option<Offer> {
        let (firmware, files) = self.of(name)?;
        let newest = firmware.newest(&self.model, files.as_ref()?)?;
        // Far below what a float holds as a whole number.
        #[allow(clippy::cast_precision_loss)]
        let size = newest.size as f64;
        Some(Offer { version: newest.version().to_owned(), size, address: newest.address(firmware.list.as_deref()?) })
    }

    /// Whether the newest file of this firmware has this SHA-256.
    #[must_use]
    pub fn is_newest(&self, name: &str, sha256: &[u8]) -> bool {
        let newest = || {
            let (firmware, files) = self.of(name)?;
            firmware.newest(&self.model, files.as_ref()?)
        };
        newest().is_some_and(|newest| newest.sha256 == sha256)
    }

    /// Whether the project of this firmware has a list that a page can read.
    #[must_use]
    pub fn has_list(&self, name: &str) -> bool {
        self.of(name).is_some_and(|(firmware, _)| firmware.list.is_some())
    }

    /// The page of its project where an owner finds it.
    #[must_use]
    pub fn page(&self, name: &str) -> Option<String> {
        let (firmware, _) = self.of(name)?;
        let link = |(of, source): &(String, Source)| match source {
            Source::Link(link) if *of == self.model => Some(link.clone()),
            _ => None,
        };
        let list = firmware.list.as_ref().map(|list| format!("https://github.com/{list}/releases"));
        firmware.files.iter().find_map(link).or(list)
    }

    /// The firmware that this file is. `None` if no list has it, and for one without a list if it was never tried here.
    #[must_use]
    pub fn whose(&self, file: &File) -> Option<Whose> {
        let picked = file.picked.as_ref()?;
        self.all.iter().find_map(|(firmware, files)| {
            let version = match compare(firmware, &self.model, files.as_deref(), &picked.sha256) {
                Compared::Same(offered) => Some(offered.version().to_owned()),
                _ if picked.was_tried_as(firmware, &self.model) => None,
                _ => return None,
            };
            Some(Whose { firmware: firmware.name.clone(), version })
        })
    }

    /// Whether the file calls itself by the name of a known firmware that is not this one.
    #[must_use]
    pub fn is_another(&self, name: &str, file: &File) -> bool {
        let is_not_this = |own: &&String| self.of(name).is_some_and(|(firmware, _)| !firmware.may_call_itself(own));
        file.name.as_ref().filter(is_not_this).is_some_and(|own| self.of(own).is_some())
    }

    /// What the project's list says of a file that is given as this firmware: `same`, `another`, `no-list` or `no-answer`.
    #[must_use]
    pub fn compare(&self, name: &str, file: &File) -> Option<String> {
        let ((firmware, files), picked) = (self.of(name)?, file.picked.as_ref()?);
        let said = match compare(firmware, &self.model, files.as_deref(), &picked.sha256) {
            Compared::Same(_) => "same",
            Compared::Another => "another",
            Compared::NoList => "no-list",
            Compared::NoAnswer => "no-answer",
        };
        Some(said.to_owned())
    }
}

impl Lists {
    fn of(&self, name: &str) -> Option<&(Firmware, Option<Vec<Offered>>)> {
        self.all.iter().find(|(firmware, _)| firmware.name == name)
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
