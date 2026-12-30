//! What would be written, before the yes. Either a backup comes back, or both slots are set up.

use inkswitch_core::backup::{CheckedBackup, Description};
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
    Restore { flash: Vec<u8>, told: Box<Restored> },
    SetUp { backup: Box<CheckedBackup>, setup: Box<Setup>, told: Box<Sets> },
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

    /// Whether this build can write it. No other does before it was tried on a reader.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn can_begin(&self) -> bool {
        cfg!(feature = "untried")
    }
}
