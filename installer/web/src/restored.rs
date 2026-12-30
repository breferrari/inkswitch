//! What a restore writes, before the yes: what is in the backup, and whether it may go to this reader.

use inkswitch_core::backup::{Description, Hashes};
use inkswitch_core::marks::Mark;
use inkswitch_core::overview::{overview, Next};
use inkswitch_core::releases::Firmware;
use inkswitch_core::restore::range;
use inkswitch_core::{inside, Answers, FlashRange, Inkswitch, Profile, Report};
use wasm_bindgen::prelude::wasm_bindgen;

use crate::check::FIRMWARES;
use crate::overview::Overview;

/// A backup that may go back to a reader like the one that was checked. Whether it is that very reader is asked after the yes,
/// before the first write.
#[wasm_bindgen]
#[cfg_attr(not(feature = "untried"), allow(dead_code))]
pub struct Plan {
    pub(crate) flash: Vec<u8>,
    pub(crate) description: Description,
    pub(crate) chip: u32,
    holds: Report,
    overview: Option<Overview>,
    picked: String,
}

#[wasm_bindgen]
impl Plan {
    /// The day on which the backup was made.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn date(&self) -> String {
        self.description.date.clone()
    }

    /// The model that its description names, if that is not the picked one. The address decides whose backup it is.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn other_model(&self) -> Option<String> {
        let model = &self.description.model;
        (!model.is_empty() && *model != self.picked).then(|| model.clone())
    }

    /// What will be on the reader. `None` if its table is not one of the picked model's.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn overview(&self) -> Option<Overview> {
        self.overview.clone()
    }

    /// `absent` or `whole`: whether inkswitch will be on it. `None` if that cannot be told.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn inkswitch(&self) -> Option<String> {
        let has = |is: &Inkswitch| if *is == Inkswitch::Absent { "absent" } else { "whole" };
        self.holds.inkswitch.as_ref().map(|is| has(is).to_owned())
    }

    /// What stands against a whole start from it, in the words of the rules. It stops nothing: the reader was like that.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn doubts(&self) -> Vec<String> {
        self.holds.refusals.iter().map(ToString::to_string).collect()
    }

    /// Whether this build can write it. No other does before a restore was tried on a reader.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn can_begin(&self) -> bool {
        cfg!(feature = "untried")
    }
}

impl Plan {
    /// `whole` is the flash of the reader, as its chip says, and `chip` its number.
    pub(crate) fn of(
        profile: &Profile,
        (known, marks): (&[Firmware], &[Mark]),
        reader: (&Report, Option<FlashRange>, u32),
        flash: Vec<u8>,
        description: &str,
    ) -> Result<Self, String> {
        let (report, whole, chip) = reader;
        let description = Description::parse(description).map_err(|e| e.to_string())?;
        description.compare(&Hashes::of(&flash)).map_err(|e| e.to_string())?;
        let whole = range(report, whole, &description).map_err(|e| e.to_string())?;
        let holds = inside(std::slice::from_ref(profile), &description.chip, flash.clone());
        if matches!(holds.inkswitch, Some(Inkswitch::Partial(_))) {
            return Err("it was made in the middle of an install, and a reader with it may not start".to_owned());
        }
        let overview = holds.layout.and_then(|_| {
            let mut answers = Answers::default();
            answers.flash(whole, Some(flash.clone()));
            match overview(profile, &answers, FIRMWARES, marks) {
                Next::Done(all) => Some(Overview::of(&all, &profile.model, known)),
                Next::Ask { .. } => None,
            }
        });
        Ok(Self { flash, description, chip, holds, overview, picked: profile.model.clone() })
    }
}
