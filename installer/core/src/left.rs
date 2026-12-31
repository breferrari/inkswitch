//! Whether something lies in a slot that begins with no firmware. A write puts the beginning last, so one that was cut off looks like
//! an empty slot, and what is behind it tells the two apart. It can also be what an earlier firmware left.
use crate::answers::{Answers, Stop};
use crate::chip::Operation;
use crate::overview::{Holds, Overview, Purpose};
use crate::profile::Profile;

/// How far apart the looks are. Every firmware for a reader is longer.
const APART: usize = 0x4_0000;
const LOOK: u32 = 256;

/// For each slot of the overview, whether that is so. What cannot be read counts as nothing.
///
/// # Errors
/// Gives what has to be asked first. Then this is called again with the answer.
pub fn left(profile: &Profile, answers: &Answers, all: &Overview) -> Result<Vec<bool>, Operation> {
    let places = all.places.iter().filter(|place| place.purpose == Purpose::Slot);
    let mut found = Vec::new();
    for (slot, place) in all.slots.iter().zip(places) {
        let mut is_left = false;
        for at in (0..place.size).step_by(APART).filter(|_| slot.holds == Holds::Nothing) {
            match answers.bytes(place.offset + at, LOOK.min(place.size - at), profile.flash_bytes) {
                Ok(bytes) if bytes.iter().all(|byte| *byte == 0xFF) => {}
                Ok(_) => {
                    is_left = true;
                    break;
                }
                Err(Stop::Ask(operation)) => return Err(operation),
                Err(Stop::Unreadable) => break,
            }
        }
        found.push(is_left);
    }
    Ok(found)
}
