//! What a restore brings: what is in the backup, and whether it may go to this reader.

use inkswitch_core::backup::{Description, Hashes};
use inkswitch_core::marks::Mark;
use inkswitch_core::releases::Firmware;
use inkswitch_core::restore::range;
use inkswitch_core::{inside, FlashRange, Inkswitch, Profile, Report};
use wasm_bindgen::prelude::wasm_bindgen;

use crate::overview::Overview;
use crate::plan::{Plan, What};

/// What is in a backup that may go back to a reader like the one that was checked.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Restored {
    /// The day on which the backup was made.
    pub date: String,
    /// The model that its description names, if that is not the picked one. The address decides whose backup it is.
    pub other_model: Option<String>,
    /// What will be on the reader. `None` if its table is not one of the picked model's.
    pub overview: Option<Overview>,
    /// `absent` or `whole`: whether inkswitch will be on it. `None` if that cannot be told.
    pub inkswitch: Option<String>,
    /// What stands against a whole start from it, in the words of the rules. It stops nothing: the reader was like that.
    pub doubts: Vec<String>,
}

impl Plan {
    /// `whole` is the flash of the reader, as its chip says, and `chip` its number.
    pub(crate) fn restore(
        profile: &Profile,
        data: (&[Firmware], &[Mark]),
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
        let overview = holds.layout.and_then(|_| Overview::inside(profile, data, whole, flash.clone()));
        let has = |is: &Inkswitch| if *is == Inkswitch::Absent { "absent" } else { "whole" };
        let model = &description.model;
        let told = Restored {
            date: description.date.clone(),
            other_model: (!model.is_empty() && *model != profile.model).then(|| model.clone()),
            overview,
            inkswitch: holds.inkswitch.as_ref().map(|is| has(is).to_owned()),
            doubts: holds.refusals.iter().map(ToString::to_string).collect(),
        };
        Ok(Self { address: description.mac, chip, what: What::Restore { flash, told: Box::new(told) } })
    }
}
