//! Firmwares that no backup has: a run before put them there with other files, and was cut.
use crate::add::Released;
use crate::backup::CheckedBackup;
use crate::held::{self, Held};
use crate::list::Places;
use crate::profile::Profile;

/// What is whole on the reader now, and is neither in the backup nor in the files. `new` are the files, and `reader` is what
/// the reader holds now. `rules` is the text of `profiles/firmwares.txt`.
///
/// The firmwares of the backup count as written ones, and not only as saved ones: a set-up moves them, so a cut may have left a piece
/// of one in another slot.
#[must_use]
pub fn unsaved(
    profile: &Profile,
    backup: &CheckedBackup,
    new: [Option<&Released>; 2],
    reader: &[u8],
    rules: &str,
) -> Vec<Held> {
    let Some(places) = Places::of(profile) else { return Vec::new() };
    let old = places.shipped.map(|s| s.0).into_iter().chain([places.slots[1].offset]);
    let mut had: Vec<&[u8]> = old.filter_map(|at| backup.flash().get(at as usize..)).collect();
    had.extend(new.into_iter().flatten().map(Released::bytes));
    let slots = (0u8..).zip(&places.slots);
    slots
        .filter_map(|(slot, place)| {
            let now = reader.get(place.offset as usize..(place.offset + place.size) as usize)?;
            held::unsaved(slot, now, &backup.chip, &[], &had, rules)
        })
        .collect()
}
