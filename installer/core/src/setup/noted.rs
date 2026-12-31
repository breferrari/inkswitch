//! The names that a set-up wrote before it was cut off.

use crate::backup::CheckedBackup;
use crate::held::latest;
use crate::list::Places;
use crate::profile::Profile;
use crate::record::Record;
use crate::steps::{Part, Steps};

/// For each slot the name that this set-up already gave to the firmware it holds in the end. `None` where the record on the reader
/// is that of the backup, was cut itself, or has another firmware in that slot so far. `steps` may have been planned
/// with any names, and `reader` is as long as the flash.
#[must_use]
pub fn noted(profile: &Profile, backup: &CheckedBackup, steps: &Steps, reader: &[u8]) -> [Option<String>; 2] {
    find(profile, backup, steps, reader).unwrap_or_default()
}

fn find(profile: &Profile, backup: &CheckedBackup, steps: &Steps, reader: &[u8]) -> Option<[Option<String>; 2]> {
    let place = Places::of(profile)?.record;
    let there = latest(reader.get(place.offset as usize..(place.offset + place.size) as usize)?)?.1;
    let is_old = latest(backup.part(place.offset, place.size)?).is_some_and(|(_, old)| old.sequence == there.sequence);
    if is_old {
        return None;
    }
    let last: Record = latest(&steps.all().iter().rev().find(|write| write.part == Part::Record)?.bytes)?.1;
    let name = |slot: usize| {
        let (is, ends) = (there.slots.get(slot)?, last.slots.get(slot)?);
        // An image without a hash cannot be told from another one.
        (is.sha256 == ends.sha256 && is.sha256 != [0; 32] && !is.name.is_empty()).then(|| is.name.clone())
    };
    Some([name(0), name(1)])
}
