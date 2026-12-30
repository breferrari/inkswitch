//! What a look at the slots says already of a set-up, before a backup is compared and anything is planned. [`super::plan`] refuses the same.
use super::SetupRefusal;
use crate::install::InstallRefusal;
use crate::overview::{Holds, Overview, Slot, Update};
use crate::releases::{not_seen, Firmware};

/// Why no set-up can begin from these slots, whatever is chosen.
#[must_use]
pub fn against(overview: &Overview) -> Option<SetupRefusal> {
    let on_trial = (0..).zip(&overview.slots).find(|(_, slot)| slot.update == Some(Update::OnTrial));
    if let Some((number, _)) = on_trial {
        return Some(InstallRefusal::OnTrial(number).into());
    }
    let is_empty = overview.slots.iter().all(|slot| slot.holds != Holds::Whole);
    is_empty.then(|| InstallRefusal::NoFirmware.into())
}

/// Why the firmware in this slot, 0 or 1, cannot be kept. `model` is brand and name.
#[must_use]
pub fn against_keeping(slot: &Slot, number: u8, model: &str, known: &[Firmware]) -> Option<SetupRefusal> {
    if slot.update == Some(Update::Undone) {
        return Some(SetupRefusal::Undone(number));
    }
    // A whole slot always has its sum. The others hold nothing that could be kept.
    let own = slot.own.as_ref().map(|(name, version)| (name.as_str(), version.as_str()));
    let (why, is_that_file) = not_seen(known, model, &slot.sha256?, own)?;
    let (version, way) = (why.version.clone(), why.way.clone());
    Some(SetupRefusal::NotSeenToWork { slot: number, is_that_file, version, way })
}
