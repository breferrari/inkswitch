//! What would be written, before the yes. Either a backup comes back, or both slots are set up.

use inkswitch_core::backup::{CheckedBackup, Description};
use inkswitch_core::lead::Found;
use inkswitch_core::setup::Setup;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::restored::Restored;
use crate::sets::Sets;

/// A plan for the reader that was checked. Whether that very reader is connected is asked after the yes, before the first write.
#[wasm_bindgen]
#[cfg_attr(not(feature = "untried"), allow(dead_code))]
pub struct Plan {
    pub(crate) description: Description,
    pub(crate) chip: u32,
    pub(crate) what: What,
}

/// What a [`Plan`] is for, with all the bytes of it.
#[cfg_attr(not(feature = "untried"), allow(dead_code))]
pub(crate) enum What {
    Restore {
        flash: Vec<u8>,
        told: Box<Restored>,
    },
    /// `found` is what is on a reader that a set-up was cut off on. Without it the reader is as the backup has it.
    SetUp {
        backup: Box<CheckedBackup>,
        setup: Box<Setup>,
        told: Box<Sets>,
        found: Option<Found>,
    },
}

#[wasm_bindgen]
impl Plan {
    /// What a restore brings. `None` for a set-up.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn restored(&self) -> Option<Restored> {
        if let What::Restore { told, .. } = &self.what {
            Some((**told).clone())
        } else {
            None
        }
    }

    /// What a set-up changes. `None` for a restore.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn sets(&self) -> Option<Sets> {
        if let What::SetUp { told, .. } = &self.what {
            Some((**told).clone())
        } else {
            None
        }
    }

    /// How many writes of a set-up are done already, because it was begun before.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn done(&self) -> u32 {
        let What::SetUp { found: Some(found), .. } = &self.what else { return 0 };
        u32::try_from(found.begin).unwrap_or(u32::MAX)
    }

    /// Whether all of a set-up is there already.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn is_over(&self) -> bool {
        matches!(&self.what, What::SetUp { found: Some(found), setup, .. } if found.begin == setup.steps.count())
    }

    /// Whether this build can write it. No other does before it was tried on a reader.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn can_begin(&self) -> bool {
        cfg!(feature = "untried")
    }
}
