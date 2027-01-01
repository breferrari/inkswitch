//! What an owner sees of a reader before anything is chosen: what is in each slot, and what the other parts are for.
//!
//! It goes on where [`check`](crate::check()) ends, for a reader that nothing stands against. It asks for otadata, for
//! inkswitch's record, and for each firmware to its own length. It never asks for the settings, the files or the crash log
//! of a firmware.
use sha2::{Digest, Sha256};

use crate::answers::{Answers, Stop};
use crate::apart::{Keeps, Pair};
use crate::check::{START_BYTES, TABLE_AT};
use crate::chip::{id_of, Operation};
use crate::held::latest;
use crate::image::{self, Content, Image};
use crate::install::shown;
use crate::marks::{of_another, Mark};
use crate::names;
use crate::otadata::Otadata;
use crate::profile::Profile;
use crate::record::Record;
use crate::table::{self, Partition};

/// What comes next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Next {
    /// This has to be asked, and [`overview`] called again with the answer.
    Ask {
        /// What to ask.
        operation: Operation,
        /// The slot, 0 or 1, whose firmware is read whole. That takes a while.
        slot: Option<u8>,
    },
    /// Nothing is missing.
    Done(Overview),
}

/// What is on a reader.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Overview {
    /// The slots, in the order of the table.
    pub slots: Vec<Slot>,
    /// All of the table, in its order, the slots too.
    pub places: Vec<Place>,
    /// What the two whole firmwares are to each other, if there are two.
    pub pair: Option<Pair>,
}

/// A slot for a firmware.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slot {
    /// What is in it.
    pub holds: Holds,
    /// What to call the firmware. `None` if it does not say, or says something that cannot be shown.
    pub name: Option<String>,
    /// Its version, in the same way.
    pub version: Option<String>,
    /// What otadata says of an update in it.
    pub update: Option<Update>,
    /// Whether it starts, or stands first in the boot menu. No slot does while an update is on trial: that decides itself at
    /// the next start.
    pub starts: bool,
    /// The SHA-256 of a whole firmware, as that of a file.
    pub sha256: Option<[u8; 32]>,
    /// What the firmware says of itself: the project's name, and the version. Not made for being shown.
    pub own: Option<(String, String)>,
    /// The mark in a whole firmware that was built for another model than the profile's.
    pub for_another: Option<Mark>,
    /// Whether a whole firmware leaves a slot with the read-only mark alone.
    pub keeps: Option<Keeps>,
}

/// What is in a slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Holds {
    /// Nothing, or no firmware.
    Nothing,
    /// A firmware that a loader starts.
    Whole,
    /// One that is cut off, changed, or for another chip.
    Damaged,
    /// The reader did not give it.
    Unread,
}

/// An update that a firmware put there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Update {
    /// It has not said yet that it works.
    OnTrial,
    /// It did not say so, and the reader goes on with the other firmware.
    Undone,
}

impl Update {
    /// What to say of it in this slot, 0 or 1. Read out of otadata: the owner may not have seen it happen.
    #[must_use]
    pub fn says(self, slot: u8) -> String {
        let slot = if slot == 0 { "first" } else { "second" };
        match self {
            Self::OnTrial => {
                format!("the update in the {slot} slot has not said yet that it works. The next start may bring the other firmware back")
            }
            Self::Undone => {
                format!("the update in the {slot} slot did not work, and the reader went back to the other firmware")
            }
        }
    }
}

/// A part of the flash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    /// Its name in the table.
    pub label: String,
    /// Where it begins.
    pub offset: u32,
    /// How long it is.
    pub size: u32,
    /// What it is for.
    pub purpose: Purpose,
}

/// What a part of the flash is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    /// The settings of a firmware, with the owner's networks and their passwords.
    Settings,
    /// Which slot starts.
    Choice,
    /// A slot for a firmware.
    Slot,
    /// The boot menu.
    Menu,
    /// What inkswitch remembers.
    Record,
    /// Files of a firmware.
    Files,
    /// What was left by the last crash.
    Crash,
    /// Nothing that is known here.
    Other,
}

/// Decides from what a reader has answered so far, `check`'s answers included. `rules` is the text of
/// `profiles/firmwares.txt`, and `marks` is what `profiles/models.toml` has.
#[must_use]
pub fn overview(profile: &Profile, answers: &Answers, rules: &str, marks: &[Mark]) -> Next {
    match look(profile, answers, rules, marks) {
        Ok(overview) => Next::Done(overview),
        Err((Stop::Ask(operation), slot)) => Next::Ask { operation, slot },
        Err((Stop::Unreadable, _)) => Next::Done(Overview::default()),
    }
}

fn look(profile: &Profile, answers: &Answers, rules: &str, marks: &[Mark]) -> Result<Overview, (Stop, Option<u8>)> {
    let size = profile.flash_bytes;
    let quick = |stop| (stop, None);
    let start = answers.bytes(0, START_BYTES, size).map_err(quick)?;
    let table = table::parse(start.get(TABLE_AT as usize..).unwrap_or_default(), size);
    // What cannot be read is as if it said nothing.
    let small = |p: Option<&Partition>| match p.map(|p| answers.bytes(p.offset, p.size, size)) {
        Some(Err(Stop::Ask(operation))) => Err((Stop::Ask(operation), None)),
        Some(Ok(bytes)) => Ok(Some(bytes)),
        _ => Ok(None),
    };
    let otadata = small(table.find(1, 0))?.and_then(Otadata::read);
    let record = small(table.find(1, 0x40))?.and_then(latest).map(|(_, record)| record);

    let (mut slots, mut whole) = (Vec::new(), Vec::new());
    for p in table.partitions.iter().filter(|p| purpose(p) == Purpose::Slot) {
        let number = u8::try_from(slots.len()).unwrap_or(u8::MAX);
        let (mut slot, bytes) =
            slot(profile, answers, p, number, record.as_ref(), rules).map_err(|stop| (stop, Some(number)))?;
        slot.for_another = of_another(bytes, marks, &profile.model).cloned();
        if slot.holds == Holds::Whole {
            whole.push(bytes);
        }
        slots.push(slot);
    }
    let pair = <[&[u8]; 2]>::try_from(whole).ok().map(|two| Pair::of(two, rules));
    if let Some(otadata) = otadata {
        mark(&mut slots, &otadata, record.as_ref());
    } else if let Some(first) = slots.iter_mut().find(|s| s.holds == Holds::Whole) {
        first.starts = true;
    }
    let place = |p: &Partition| Place { label: p.label.clone(), offset: p.offset, size: p.size, purpose: purpose(p) };
    Ok(Overview { slots, places: table.partitions.iter().map(place).collect(), pair })
}

/// What is in a slot, and the bytes of a whole firmware, to its own end.
fn slot<'a>(
    profile: &Profile,
    answers: &'a Answers,
    place: &Partition,
    number: u8,
    record: Option<&Record>,
    rules: &str,
) -> Result<(Slot, &'a [u8]), Stop> {
    let mut slot = Slot {
        holds: Holds::Unread,
        name: None,
        version: None,
        update: None,
        starts: false,
        sha256: None,
        own: None,
        for_another: None,
        keeps: None,
    };
    let read = |at, length| answers.bytes(place.offset + at, length, profile.flash_bytes);
    let content = match image::read(place.size, |at, length| read(at, length).map(<[u8]>::to_vec)) {
        Err(Stop::Unreadable) => return Ok((slot, &[])),
        other => other?,
    };
    let Content::Image(image) = content else {
        slot.holds = if content == Content::None { Holds::Nothing } else { Holds::Damaged };
        return Ok((slot, &[]));
    };
    let bytes = match read(0, image.length) {
        Err(Stop::Unreadable) => return Ok((slot, &[])),
        other => other?,
    };
    if !image.starts(bytes, id_of(&profile.chip)) {
        slot.holds = Holds::Damaged;
        return Ok((slot, &[]));
    }
    slot.holds = Holds::Whole;
    slot.sha256 = Some(Sha256::digest(bytes).into());
    slot.keeps = Some(Keeps::of(bytes));
    slot.own = image.details.as_ref().map(|d| (d.name.clone(), d.version.clone()));
    (slot.name, slot.version) = called(&image, bytes, number, record, rules);
    Ok((slot, bytes))
}

/// The name and the version. The record's count for the very image that it was written for.
fn called(
    image: &Image,
    bytes: &[u8],
    number: u8,
    record: Option<&Record>,
    rules: &str,
) -> (Option<String>, Option<String>) {
    let kept = record.and_then(|r| r.slots.get(usize::from(number)));
    let kept = kept.filter(|k| Some(k.sha256) == image.sha256 && !k.name.is_empty());
    let own = image.details.as_ref();
    let name = kept.map(|k| k.name.clone()).or_else(|| names::suggest(own.map(|d| d.name.as_str()), bytes, rules));
    let version = kept.map(|k| k.version.clone()).filter(|v| !v.is_empty());
    let version = version.or_else(|| {
        let own = own.map(|d| (d.name.as_str(), d.version.as_str()));
        names::version(name.as_deref().unwrap_or_default(), own, bytes, rules)
    });
    // Somebody else wrote both.
    (name.filter(|n| shown(n)), version.filter(|v| shown(v)))
}

fn mark(slots: &mut [Slot], otadata: &Otadata, record: Option<&Record>) {
    let named = otadata.slot();
    let on_trial = otadata.on_trial();
    for (number, slot) in (0..).zip(slots.iter_mut()) {
        // One that the record knows was told of, and may be of the firmware before the one that is there now.
        let told = |sequence: u32| record.is_some_and(|r| r.otadata_seen.contains(&sequence));
        if on_trial && named == Some(number) {
            slot.update = Some(Update::OnTrial);
        } else if otadata.undone(number).is_some_and(|sequence| !told(sequence)) {
            slot.update = Some(Update::Undone);
        }
    }
    if on_trial {
        return;
    }
    let is_whole = |slots: &[Slot], at: usize| slots.get(at).is_some_and(|s| s.holds == Holds::Whole);
    let named = usize::from(named.unwrap_or(0));
    let starts = if is_whole(slots, named) { Some(named) } else { (0..slots.len()).find(|at| is_whole(slots, *at)) };
    if let Some(slot) = starts.and_then(|at| slots.get_mut(at)) {
        slot.starts = true;
    }
}

fn purpose(p: &Partition) -> Purpose {
    match (p.kind, p.subtype) {
        (0, 0) => Purpose::Menu,
        (0, 0x10..=0x1F) => Purpose::Slot,
        (1, 0) => Purpose::Choice,
        (1, 2) => Purpose::Settings,
        (1, 3) => Purpose::Crash,
        (1, 0x40) => Purpose::Record,
        (1, 0x81..=0x83) => Purpose::Files,
        _ => Purpose::Other,
    }
}
