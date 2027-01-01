//! A file that the owner gave, as the page shows it.

use inkswitch_core::apart::Keeps;
use inkswitch_core::picked::{Fault, Picked, PickedRefusal};
use inkswitch_core::releases::Firmware;
use inkswitch_core::tried::How;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::check::FIRMWARES;

/// What a picked file is, or why it is not taken. [`crate::Check`] makes it, because that knows the reader.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    /// Why it is not taken.
    pub refusal: Option<String>,
    /// The kind of that: `damaged`, `model`, `long`, `version` or `none`, if there is no firmware in it.
    pub fault: Option<String>,
    /// Whether its version is known and was never tried with inkswitch.
    pub is_untried: bool,
    /// What the firmware in it calls itself. Somebody else wrote it.
    pub name: Option<String>,
    /// Its version, in the same way.
    pub version: Option<String>,
    /// Whether the firmware was taken out of a file with a loader and a table, which are not used.
    pub from_package: bool,
    /// Whether the firmware carries a hash of itself. Without one, some damage would not be seen.
    pub has_hash: bool,
    /// Whether the firmware may write over a slot with the read-only mark.
    pub ignores_mark: bool,
    /// The SHA-256 of the file.
    pub sha256: Option<Vec<u8>>,
    /// Nothing only if there is a refusal.
    pub(crate) picked: Option<Picked>,
}

#[wasm_bindgen]
impl File {
    /// The same once more, for what takes one: the page keeps its own.
    #[must_use]
    pub fn copy(&self) -> File {
        self.clone()
    }
}

impl File {
    /// `known` are the firmwares of the data, and `model` brand and name.
    pub(crate) fn of(from: Result<Picked, PickedRefusal>, known: &[Firmware], model: &str) -> Self {
        let (refusal, fault, picked) = match from {
            Ok(picked) => (None, None, Some(picked)),
            Err(why) => (Some(why.to_string()), Some(why.fault()), None),
        };
        let fault = fault.map(|fault| match fault {
            Fault::Damaged => "damaged",
            Fault::Model => "model",
            Fault::Long => "long",
            Fault::Version => "version",
            Fault::None => "none",
        });
        let how = picked.as_ref().map(|p| p.tried(FIRMWARES, known, model));
        let (name, version) = picked.as_ref().map(|p| p.called(FIRMWARES)).unwrap_or_default();
        Self {
            refusal,
            fault: fault.map(str::to_owned),
            is_untried: matches!(how, Some(How::Newer | How::Never)),
            name,
            version,
            from_package: picked.as_ref().is_some_and(|p| p.from_package),
            has_hash: picked.as_ref().is_some_and(|p| p.firmware.has_hash()),
            ignores_mark: picked.as_ref().is_some_and(|p| p.firmware.keeps() != Keeps::Yes),
            sha256: picked.as_ref().map(|p| p.sha256.to_vec()),
            picked,
        }
    }
}
