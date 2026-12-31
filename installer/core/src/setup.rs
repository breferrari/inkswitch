//! What both slots hold afterwards, chosen at once: for each one to keep what is there, or a new firmware.
//!
//! The order is in `order.rs`. `install` and `add` are cases of it, with refusals of their own.
mod called;
mod early;
mod names;
mod order;
mod refusal;
mod there;
mod unsaved;

use sha2::{Digest, Sha256};

use crate::add::Released;
use crate::apart::{Keeps, Pair};
use crate::backup::CheckedBackup;
use crate::check::{inside, START_BYTES};
use crate::chip::FlashRange;
use crate::held::{self, List};
use crate::install::{self, Built, InstallRefusal};
use crate::list::Places;
use crate::otadata::Otadata;
use crate::profile::Profile;
use crate::record::Identity;
use crate::releases::{self, Firmware as Known};
use crate::report::{Inkswitch, Loader, Report};
use crate::steps::{Part, Piece, Steps, Write};
use crate::tried::{tried, Tried};

use names::names_of;
use there::{sold, with_inkswitch, Now, There};

pub use called::{called, Called};
pub use early::{against, against_keeping};
pub(crate) use order::{blank, on_sold, New, Order, Sold, Stuck, Whole};
pub use order::{Anchor, Standing};
pub use refusal::SetupRefusal;
pub use unsaved::unsaved;

/// What a slot shall hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice<'a> {
    /// What is there stays, under this name. `None` leaves it the name that it has.
    Keep(Option<&'a str>),
    /// This firmware, under this name.
    New(&'a Released, &'a str),
}

/// What the owner wants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wish<'a> {
    /// For each slot.
    pub choices: [Choice<'a>; 2],
    /// The slot that starts in the end, 0 or 1. `None` takes the firmware that starts now, wherever it ends up, or else the
    /// other one that is kept, or else the only one that there is. Where both are new, one has to be named.
    pub start: Option<u8>,
}

/// What the project knows of firmwares.
#[derive(Debug, Clone, Copy)]
pub struct Data<'a> {
    /// The text of `profiles/firmwares.txt`.
    pub rules: &'a str,
    /// What `profiles/releases.toml` has.
    pub known: &'a [Known],
}

/// What a slot holds afterwards.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slot {
    /// Its name in the menu.
    pub name: String,
    /// Where it comes from.
    pub standing: Standing,
    /// The SHA-256 of all its bytes, as that of a file.
    pub sha256: [u8; 32],
    /// The name of the known firmware that it is, by that sum, and what its own update does to the other slot. `None` where nobody saw it.
    pub known: Option<(String, Option<String>)>,
    /// Whether it leaves a slot alone that is marked as read-only.
    pub keeps: Keeps,
    /// How far it was tried. An older version than one of the same firmware on the reader is said to be older than that one.
    pub tried: Tried,
}

/// What a set-up would do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Setup {
    /// What each slot holds afterwards.
    pub after: [Option<Slot>; 2],
    /// The names of the firmwares that go, and are then only in the backup. `None` for one that cannot be told.
    pub goes: Vec<Option<String>>,
    /// The slots, 0 or 1, with something that is not whole. A write may go over it.
    pub broken: Vec<u8>,
    /// The slot that starts in the end, 0 or 1.
    pub start: u8,
    /// What starts if the write with the same number is cut. A cut in the loader or the table needs USB. `None` where no
    /// firmware starts: only on a reader on which none did before, and only in the first writes.
    pub anchors: Vec<Option<Anchor>>,
    /// The writes, by their number from 0 on, that leave a firmware to inkswitch's loader which was not seen to work there. It
    /// is whole and it starts, but its owner may need the backup over USB.
    pub doubtful: Vec<usize>,
    /// The original loader and table, to be saved before the first write, on a reader without inkswitch.
    pub originals: Option<Vec<u8>>,
    /// Whether both slots are marked as read-only afterwards.
    pub apart: bool,
    /// What the two firmwares are to each other, if both were there before and stay, and are not marked
    /// already.
    pub pair: Option<Pair>,
    /// What is written.
    pub steps: Steps,
}

/// Whether a set-up may begin on this reader, as far as that can be told without a backup. `goes_on` is for a run after a cut.
///
/// # Errors
/// Says why not.
pub fn fits(reader: &Report, goes_on: bool) -> Result<(), SetupRefusal> {
    if !reader.refusals.is_empty() {
        return Err(InstallRefusal::Checked.into());
    }
    match reader.inkswitch {
        Some(Inkswitch::Partial(_)) if !goes_on => Err(SetupRefusal::Partly),
        Some(Inkswitch::Absent) if !goes_on && reader.loader == Some(Loader::Broken) => {
            Err(InstallRefusal::NoLoader.into())
        }
        _ => Ok(()),
    }
}

/// Plans a set-up. `reader` is what `check` found on the reader.
///
/// # Errors
/// Says why nothing may be written.
pub fn plan(
    profile: &Profile,
    reader: &Report,
    backup: &CheckedBackup,
    built: &Built,
    wish: Wish,
    data: Data,
) -> Result<Setup, SetupRefusal> {
    let refused = || SetupRefusal::Install(InstallRefusal::Profile);
    let is_there = reader.inkswitch == Some(Inkswitch::Whole)
        && inside(std::slice::from_ref(profile), &backup.chip, backup.flash().to_vec()).inkswitch
            == Some(Inkswitch::Whole);
    let at = |place: &(u32, u32)| backup.part(place.0, place.1);

    let places = Places::of(profile).ok_or_else(refused)?;
    let otadata =
        Otadata::read(at(&(places.otadata.offset, places.otadata.size)).ok_or_else(refused)?).ok_or_else(refused)?;
    let there = if is_there {
        with_inkswitch(profile, reader, backup, &places, data.rules)?
    } else {
        sold(profile, reader, backup, data.rules)?
    };
    let There { now, broken, record } = there;
    let is_whole = |slot: &u8| now.get(usize::from(*slot)).is_some_and(Option::is_some);
    let runs = otadata.slot().filter(is_whole).or_else(|| [0, 1].into_iter().find(is_whole));
    let Wish { mut choices, start } = wish;
    if runs.is_none() && !choices.iter().any(|choice| matches!(choice, Choice::New(..))) {
        return Err(InstallRefusal::NoFirmware.into());
    }
    // Where nothing starts, no trial ends.
    if let Some(slot) = otadata.slot().filter(|_| runs.is_some() && otadata.on_trial()) {
        return Err(InstallRefusal::OnTrial(slot).into());
    }

    // A new firmware that is there already is one to keep, under its new name.
    for (choice, now) in choices.iter_mut().zip(&now) {
        if let Choice::New(released, name) = *choice {
            if now.as_ref().is_some_and(|n| n.bytes == released.bytes()) {
                *choice = Choice::Keep(Some(name));
            }
        }
    }
    let names = names_of(choices, &now, is_there)?;
    let standing = [0, 1].map(|slot| match otadata.before() {
        _ if Some(slot) == runs => Standing::Runs,
        Some(before) if before == slot => Standing::Before,
        _ => Standing::Unnamed,
    });

    let new = |slot: usize| match choices.get(slot) {
        Some(Choice::New(released, name)) => {
            let is = Identity { name: (*name).to_owned(), version: String::new(), sha256: released.carried() };
            Some(New { bytes: released.bytes(), is })
        }
        _ => None,
    };
    let stuck = |stuck| match stuck {
        Stuck::NothingElse(slot) => SetupRefusal::NothingElse(slot),
        Stuck::NothingToStart(slot) => SetupRefusal::NothingToStart(slot),
        Stuck::Profile => refused(),
    };
    let model = profile.model.as_str();
    let comes = choices.iter().any(|choice| matches!(choice, Choice::New(..)));
    let pair = match &now {
        [Some(a), Some(b)] if !comes && reader.apart != Some(true) => Some(Pair::of([&a.bytes, &b.bytes], data.rules)),
        _ => None,
    };
    let is_one = pair.as_ref().is_some_and(Pair::is_one);
    let unnamed = now.each_ref().map(|now| now.as_ref().is_some_and(|n| n.not_seen(model, data.known).is_some()));
    let firmwares;
    let (order, originals, start) = if is_there {
        let whole = |slot: usize| {
            let (now, place) = (now.get(slot)?.as_ref()?, places.slots.get(slot)?);
            let piece = Piece { offset: place.offset, bytes: now.bytes.clone() };
            Some(Whole { piece, standing: *standing.get(slot)? })
        };
        let identity = |slot: usize| match now.get(slot).and_then(Option::as_ref) {
            Some(n) => Identity { name: names[slot].clone(), version: String::new(), sha256: n.carried },
            None => Identity::default(),
        };
        let blank = blank(runs.unwrap_or_default(), [identity(0), identity(1)]);
        let has_none = record.is_none();
        let (sector, mut kept) = record.unwrap_or((1, blank));
        if runs.is_none() {
            kept.slots = Default::default(); // it may name what does not start any more
        }
        let mut renamed = false;
        for (slot, is) in kept.slots.iter_mut().enumerate() {
            let is_kept =
                now.get(slot).is_some_and(Option::is_some) && matches!(choices.get(slot), Some(Choice::Keep(Some(_))));
            // Without a record the menu has the firmware's own word, and the blank one has the new name already.
            let is_said = now[slot].as_ref().is_some_and(|n| n.name.as_ref() == Some(&names[slot]));
            if is_kept && (is.name != names[slot] || (has_none && !is_said)) {
                *is = identity(slot);
                renamed = true;
            }
        }
        let list = List { places: &places, otadata, record: Some((sector, kept)), writes: Vec::new() };
        let mut order = Order::new(list, [whole(0), whole(1)], runs);
        order.unnamed = unnamed;
        // The slot that does not start first: then what is new in it can be the anchor for the other one. Where nothing starts,
        // the one that shall.
        let last = runs.unwrap_or(u8::from(start != Some(1)));
        for slot in [1 - last, last] {
            if let Some(new) = new(usize::from(slot)) {
                order.put(slot, &new).map_err(stuck)?;
                renamed = false;
            }
        }
        let start = start.or_else(|| still_there(&order)).ok_or(SetupRefusal::NoStart)?;
        order.finish(start, renamed).map_err(stuck)?;
        if order.slots.iter().all(Option::is_some) && !is_one {
            order.keep_apart(profile, backup.flash()).map_err(stuck)?;
        }
        (order, None, start)
    } else {
        firmwares = install::look(profile, reader, backup)?.1;
        let sold = Sold {
            profile,
            places: &places,
            otadata,
            built,
            firmwares: &firmwares,
            names: names.clone(),
            standing,
            unnamed,
            runs,
            is_one,
        };
        let mut order = on_sold(&sold, [new(0), new(1)]).map_err(SetupRefusal::from)?;
        let start = start.or_else(|| still_there(&order)).ok_or(SetupRefusal::NoStart)?;
        order.finish(start, false).map_err(stuck)?;
        let originals = backup.part(0, START_BYTES).ok_or_else(refused)?.to_vec();
        install::same_settings(profile, &originals, &built.loader)?;
        (order, Some(originals), start)
    };

    may_run(&order, &now, runs, choices, model, data.known)?;

    let what = |image: &[u8]| tried(image, data.rules, data.known, model);
    let there: Vec<Tried> = now.iter().flatten().map(|now| what(&now.bytes)).collect();
    let after = [0usize, 1].map(|slot| {
        let whole = order.slots.get(slot)?.as_ref()?;
        let sha256: [u8; 32] = Sha256::digest(&whole.piece.bytes).into();
        let known = releases::by_sum(data.known, model, &sha256).map(|k| (k.name.clone(), k.update.clone()));
        let (_, record) = order.list.record.as_ref()?;
        Some(Slot {
            name: record.slots.get(slot)?.name.clone(),
            standing: whole.standing,
            sha256,
            known,
            keeps: Keeps::of(&whole.piece.bytes),
            tried: what(&whole.piece.bytes).beside(&there),
        })
    });
    let goes = now.iter().flatten().filter(|n| after.iter().flatten().all(|a| a.sha256 != n.sum()));
    let goes = goes.map(|n| n.name.clone()).collect();

    let apart = order.apart;
    let anchors = order.anchors.clone();
    // Until our loader is there, it starts as it always did.
    let ours_from = order.list.writes.iter().position(|w| w.part == Part::Loader).map_or(0, |at| at + 1);
    let is_doubtful = |a: &Anchor| {
        let from = if a.standing == Standing::Copied { runs } else { Some(a.slot) };
        a.standing != Standing::New && from.is_some_and(|slot| unnamed.get(usize::from(slot)) == Some(&true))
    };
    let is_doubtful = |a: &Option<Anchor>| a.as_ref().is_some_and(is_doubtful);
    let doubtful = (0..).zip(&anchors).filter(|(i, a)| *i >= ours_from && is_doubtful(a)).map(|(i, _)| i).collect();
    let nothing_until = anchors.iter().take_while(|a| a.is_none()).count();
    let steps = steps(profile, &places, order.list.writes, is_there).ok_or_else(refused)?.nothing_until(nothing_until);
    Ok(Setup { after, goes, broken, start, anchors, doubtful, originals, apart, pair, steps })
}

/// The slot of the firmware that starts now, or else of another one that was there, or else of the only one. `None` if both are
/// new. A list never ends with the one that starts now both in its place and copied: it is copied only from the second slot, and
/// that is empty or gets a new one then.
fn still_there(order: &Order) -> Option<u8> {
    let find = |is: fn(Standing) -> bool| {
        (0u8..).zip(&order.slots).find(|(_, w)| w.as_ref().is_some_and(|w| is(w.standing))).map(|(slot, _)| slot)
    };
    let is_one = order.slots.iter().flatten().count() == 1;
    find(|s| matches!(s, Standing::Runs | Standing::Copied))
        .or_else(|| find(|s| s != Standing::New))
        .or_else(|| find(|_| true).filter(|_| is_one))
}

/// Refuses what may not be kept, not start after a cut, or not come.
fn may_run(
    order: &Order,
    now: &[Option<Now>; 2],
    runs: Option<u8>,
    choices: [Choice; 2],
    model: &str,
    known: &[Known],
) -> Result<(), SetupRefusal> {
    // Which firmware of those that were there an anchor is, and the slot that it is in now.
    let old = |anchor: Anchor| {
        let slot = match anchor.standing {
            Standing::New => return None,
            Standing::Copied => runs?,
            _ => anchor.slot,
        };
        Some((slot, now.get(usize::from(slot))?.as_ref()?))
    };
    let kept = (0u8..).zip(&order.slots).filter_map(|(slot, w)| Some(Anchor { slot, standing: w.as_ref()?.standing }));
    let kept: Vec<Anchor> = kept.collect();
    if let Some((slot, _)) =
        kept.iter().chain(order.anchors.iter().flatten()).filter_map(|a| old(*a)).find(|(_, n)| n.undone)
    {
        return Err(SetupRefusal::Undone(slot));
    }
    for (slot, now) in kept.iter().chain(&order.recorded).filter_map(|a| old(*a)) {
        if let Some((why, is_that_file)) = now.not_seen(model, known) {
            return Err(SetupRefusal::NotSeenToWork {
                slot,
                is_that_file,
                version: why.version.clone(),
                way: why.way.clone(),
            });
        }
    }
    for (slot, choice) in (0u8..).zip(choices) {
        if let Choice::New(released, _) = choice {
            if let Some((why, is_that_file)) = releases::not_seen(known, model, &released.sum(), released.own()) {
                return Err(SetupRefusal::NotSeenToWork {
                    slot,
                    is_that_file,
                    version: why.version.clone(),
                    way: why.way.clone(),
                });
            }
        }
    }
    Ok(())
}

fn steps(profile: &Profile, places: &Places, writes: Vec<Write>, is_there: bool) -> Option<Steps> {
    if is_there {
        return held::steps(writes, &places.changed(), &places.record, profile.flash_bytes);
    }
    let compared: Option<Vec<FlashRange>> = places.compared(profile.flash_bytes).into_iter().collect();
    // The menu opens once the table is there, and may write the record then.
    let menu_opens = writes.iter().position(|w| w.part == Part::Table)? + 1;
    let record = places.record.offset as usize..(places.record.offset + places.record.size) as usize;
    Some(Steps::new(writes, compared?, record)?.loose_from(menu_opens))
}
