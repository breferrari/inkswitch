//! What both slots hold afterwards, chosen at once: for each one to keep what is there, or a new firmware.
//!
//! The order is in `order.rs`. `install` and `add` are cases of it, with refusals of their own.
mod order;
mod refusal;

use sha2::{Digest, Sha256};

use crate::add::Released;
use crate::backup::CheckedBackup;
use crate::check::{inside, START_BYTES};
use crate::chip::FlashRange;
use crate::held::{self, latest, List};
use crate::image::Content;
use crate::install::{self, shown, Built, InstallRefusal};
use crate::list::Places;
use crate::names;
use crate::otadata::Otadata;
use crate::profile::Profile;
use crate::record::{self, Identity, Sector};
use crate::releases::{self, Firmware as Known, NotSeen};
use crate::report::{Inkswitch, Report};
use crate::steps::{Part, Steps, Write};

pub(crate) use order::{blank, on_sold, New, Order, Sold, Stuck, Whole};
pub use order::{Anchor, Standing};
pub use refusal::SetupRefusal;

/// What a slot shall hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice<'a> {
    /// What is there stays, under this name. `None` leaves it the name that it has.
    Keep(Option<&'a str>),
    /// This firmware, under this name.
    New(&'a Released, &'a str),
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
    /// What starts if the write with the same number is cut. A cut in the loader or the table needs USB.
    pub anchors: Vec<Anchor>,
    /// The original loader and table, to be saved before the first write, on a reader without inkswitch.
    pub originals: Option<Vec<u8>>,
    /// What is written.
    pub steps: Steps,
}

/// A slot as it is.
struct Now {
    name: Option<String>,
    bytes: Vec<u8>,
    /// The hash that the image carries.
    carried: [u8; 32],
    /// What the image says of itself: the project's name, and the version.
    own: Option<(String, String)>,
    undone: bool,
}

impl Now {
    fn of(bytes: &[u8], content: &Content, name: Option<String>, undone: bool) -> Self {
        let image = if let Content::Image(image) = content { Some(image) } else { None };
        let own = image.and_then(|i| i.details.as_ref()).map(|d| (d.name.clone(), d.version.clone()));
        let carried = image.and_then(|i| i.sha256).unwrap_or_default();
        Self { name, bytes: bytes.to_vec(), carried, own, undone }
    }

    fn sum(&self) -> [u8; 32] {
        Sha256::digest(&self.bytes).into()
    }

    fn not_seen<'a>(&self, model: &str, known: &'a [Known]) -> Option<&'a NotSeen> {
        let own = self.own.as_ref().map(|(name, version)| (name.as_str(), version.as_str()));
        releases::not_seen(known, model, &self.sum(), own)
    }
}

/// Plans a set-up. `reader` is what `check` found on the reader. `rules` is the text of `profiles/firmwares.txt`, and
/// `known` what `profiles/releases.toml` has.
///
/// # Errors
/// Says why nothing may be written.
#[allow(clippy::too_many_arguments)]
pub fn plan(
    profile: &Profile,
    reader: &Report,
    backup: &CheckedBackup,
    built: &Built,
    choices: [Choice; 2],
    start: u8,
    known: &[Known],
    rules: &str,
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
        with_inkswitch(profile, reader, backup, &places, rules)?
    } else {
        sold(profile, reader, backup, rules)?
    };
    if let Some(slot) = otadata.slot().filter(|_| otadata.on_trial()) {
        return Err(InstallRefusal::OnTrial(slot).into());
    }
    let There { now, broken, record } = there;
    let is_whole = |slot: &u8| now.get(usize::from(*slot)).is_some_and(Option::is_some);
    let runs = otadata
        .slot()
        .filter(is_whole)
        .or_else(|| [0, 1].into_iter().find(is_whole))
        .ok_or(InstallRefusal::NoFirmware)?;

    // A new firmware that is there already is one to keep, under its new name.
    let mut choices = choices;
    for (choice, now) in choices.iter_mut().zip(&now) {
        if let Choice::New(released, name) = *choice {
            if now.as_ref().is_some_and(|n| n.bytes == released.bytes()) {
                *choice = Choice::Keep(Some(name));
            }
        }
    }
    let names = names_of(choices, &now, is_there)?;
    let standing = [0, 1].map(|slot| match otadata.before() {
        _ if slot == runs => Standing::Runs,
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
    let unnamed = now.each_ref().map(|now| now.as_ref().is_some_and(|n| n.not_seen(model, known).is_some()));
    let firmwares;
    let (order, originals) = if is_there {
        let whole = |slot: usize| {
            let (now, place) = (now.get(slot)?.as_ref()?, places.slots.get(slot)?);
            let piece = crate::steps::Piece { offset: place.offset, bytes: now.bytes.clone() };
            Some(Whole { piece, standing: *standing.get(slot)? })
        };
        let identity = |slot: usize| match now.get(slot).and_then(Option::as_ref) {
            Some(n) => Identity { name: names[slot].clone(), version: String::new(), sha256: n.carried },
            None => Identity::default(),
        };
        let blank = blank(runs, [identity(0), identity(1)]);
        let (sector, mut kept) = record.unwrap_or((1, blank));
        let mut renamed = false;
        for (slot, is) in kept.slots.iter_mut().enumerate() {
            let is_kept =
                now.get(slot).is_some_and(Option::is_some) && matches!(choices.get(slot), Some(Choice::Keep(Some(_))));
            if is_kept && is.name != names[slot] {
                *is = identity(slot);
                renamed = true;
            }
        }
        let list = List { places: &places, otadata, record: Some((sector, kept)), writes: Vec::new() };
        let mut order = Order::new(list, [whole(0), whole(1)], runs);
        order.unnamed = unnamed;
        // The slot that does not start first: then what is new in it can be the anchor for the other one.
        for slot in [1 - runs, runs] {
            if let Some(new) = new(usize::from(slot)) {
                order.put(slot, &new).map_err(stuck)?;
                renamed = false;
            }
        }
        order.finish(start, renamed).map_err(stuck)?;
        (order, None)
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
        };
        let mut order = on_sold(&sold, [new(0), new(1)]).map_err(SetupRefusal::from)?;
        order.finish(start, false).map_err(stuck)?;
        let originals = backup.part(0, START_BYTES).ok_or_else(refused)?.to_vec();
        install::same_settings(profile, &originals, &built.loader)?;
        (order, Some(originals))
    };

    // Which firmware of those that were there an anchor is, and the slot that it is in now.
    let old = |anchor: Anchor| {
        let slot = match anchor.standing {
            Standing::New => return None,
            Standing::Copied => runs,
            _ => anchor.slot,
        };
        Some((slot, now.get(usize::from(slot))?.as_ref()?))
    };
    let kept = (0u8..).zip(&order.slots).filter_map(|(slot, w)| Some(Anchor { slot, standing: w.as_ref()?.standing }));
    let kept: Vec<Anchor> = kept.collect();
    if let Some((slot, _)) = kept.iter().chain(&order.anchors).filter_map(|a| old(*a)).find(|(_, n)| n.undone) {
        return Err(SetupRefusal::Undone(slot));
    }
    for (slot, now) in kept.iter().chain(&order.recorded).filter_map(|a| old(*a)) {
        if let Some(why) = now.not_seen(model, known) {
            return Err(SetupRefusal::NotSeenToWork { slot, version: why.version.clone(), way: why.way.clone() });
        }
    }
    for (slot, choice) in (0u8..).zip(&choices) {
        if let Choice::New(released, _) = choice {
            if let Some(why) = releases::not_seen(known, model, &released.sum(), released.own()) {
                return Err(SetupRefusal::NotSeenToWork { slot, version: why.version.clone(), way: why.way.clone() });
            }
        }
    }

    let after = [0usize, 1].map(|slot| {
        let whole = order.slots.get(slot)?.as_ref()?;
        let sha256: [u8; 32] = Sha256::digest(&whole.piece.bytes).into();
        let known = releases::by_sum(known, model, &sha256).map(|k| (k.name.clone(), k.update.clone()));
        let (_, record) = order.list.record.as_ref()?;
        Some(Slot { name: record.slots.get(slot)?.name.clone(), standing: whole.standing, sha256, known })
    });
    let goes = now.iter().flatten().filter(|n| after.iter().flatten().all(|a| a.sha256 != n.sum()));
    let goes = goes.map(|n| n.name.clone()).collect();

    let anchors = order.anchors.clone();
    let steps = steps(profile, &places, order.list.writes, is_there).ok_or_else(refused)?;
    Ok(Setup { after, goes, broken, start, anchors, originals, steps })
}

/// The names in the menu, also of a firmware that goes in the end.
fn names_of(choices: [Choice; 2], now: &[Option<Now>; 2], is_there: bool) -> Result<[String; 2], SetupRefusal> {
    let own = |slot: usize| now.get(slot).and_then(Option::as_ref).and_then(|n| n.name.clone()).filter(|n| shown(n));
    // On a reader without inkswitch an empty first slot gets the firmware of the second.
    let copied = !is_there && now[0].is_none() && !matches!(choices[0], Choice::New(..));
    let mut names = [String::new(), String::new()];
    for (slot, name) in (0u8..).zip(names.iter_mut()) {
        let i = usize::from(slot);
        *name = match choices[i] {
            Choice::New(_, given) => {
                check(given)?;
                own(i).unwrap_or_default()
            }
            Choice::Keep(Some(given)) if now[i].is_some() || (slot == 0 && copied) => {
                check(given)?;
                given.to_owned()
            }
            Choice::Keep(None) if slot == 0 && copied => match choices[1] {
                Choice::Keep(Some(given)) => {
                    check(given)?;
                    given.to_owned()
                }
                _ => own(1).ok_or(SetupRefusal::NoName(1))?,
            },
            Choice::Keep(None) if now[i].is_some() => own(i).ok_or(SetupRefusal::NoName(slot))?,
            Choice::Keep(_) => String::new(),
        };
    }
    let last = |slot: usize| match choices[slot] {
        Choice::New(_, given) => given,
        Choice::Keep(_) if slot == 1 && copied => "", // it has moved, or goes
        Choice::Keep(_) => names[slot].as_str(),
    };
    if !last(0).is_empty() && last(0) == last(1) {
        return Err(SetupRefusal::SameName);
    }
    Ok(names)
}

fn check(name: &str) -> Result<(), SetupRefusal> {
    if shown(name) {
        Ok(())
    } else {
        Err(InstallRefusal::Name(name.to_owned()).into())
    }
}

/// What the reader has now, if a set-up may begin from it.
struct There {
    now: [Option<Now>; 2],
    broken: Vec<u8>,
    record: Option<(u32, record::Record)>,
}

fn sold(profile: &Profile, reader: &Report, backup: &CheckedBackup, rules: &str) -> Result<There, SetupRefusal> {
    let (_, firmwares, broken) = install::look(profile, reader, backup)?;
    let otadata = Places::of(profile).and_then(|p| Otadata::read(backup.part(p.otadata.offset, p.otadata.size)?));
    let otadata = otadata.ok_or(InstallRefusal::Profile)?;
    let now = [0u8, 1].map(|slot| {
        let f = firmwares.iter().find(|f| f.from == slot)?;
        let name = names::suggest(f.name.as_deref(), f.bytes, rules);
        let own = f.name.clone().zip(f.version.clone());
        Some(Now { name, bytes: f.bytes.to_vec(), carried: f.sha256, own, undone: otadata.undone(slot).is_some() })
    });
    Ok(There { now, broken, record: None })
}

fn with_inkswitch(
    profile: &Profile,
    reader: &Report,
    backup: &CheckedBackup,
    places: &Places,
    rules: &str,
) -> Result<There, SetupRefusal> {
    let refused = InstallRefusal::Profile;
    let inside = inside(std::slice::from_ref(profile), &backup.chip, backup.flash().to_vec());
    crate::add::fits(reader)?;
    crate::add::fits(&inside)?;
    if reader.model.as_ref() != Some(&profile.model) || backup.model != profile.model {
        return Err(InstallRefusal::OtherModel.into());
    }
    let sectors = backup.part(places.record.offset, places.record.size).ok_or(refused.clone())?;
    if sectors.chunks(4096).any(|s| record::decode(s) == Sector::Later) {
        return Err(crate::add::AddRefusal::RecordLater.into());
    }
    let record = latest(sectors);
    let bytes = backup.part(places.otadata.offset, places.otadata.size).ok_or(refused.clone())?;
    let otadata = Otadata::read(bytes).ok_or(refused)?;
    let mut broken = Vec::new();
    let mut now = [None, None];
    for ((slot, content), now) in (0u8..).zip(&inside.slots).zip(now.iter_mut()) {
        let Some(whole) = held::whole(backup, places, &content.content, slot) else {
            if content.content != Content::None {
                broken.push(slot);
            }
            continue;
        };
        let name = held::name(slot, content, record.as_ref(), backup, places, rules);
        // One that the record knows may be of the firmware before the one that is there now.
        let told = |sequence: u32| record.as_ref().is_some_and(|(_, r)| r.otadata_seen.contains(&sequence));
        let undone = otadata.undone(slot).is_some_and(|sequence| !told(sequence));
        *now = Some(Now::of(&whole.bytes, &content.content, name, undone));
    }
    Ok(There { now, broken, record })
}

fn steps(profile: &Profile, places: &Places, writes: Vec<Write>, is_there: bool) -> Option<Steps> {
    if is_there {
        let ranges = [&places.otadata, &places.slots[0], &places.slots[1], &places.record].map(|p| (p.offset, p.size));
        return held::steps(writes, &ranges, &places.record, profile.flash_bytes);
    }
    let compared: Option<Vec<FlashRange>> = places.compared(profile.flash_bytes).into_iter().collect();
    // The menu opens once the table is there, and may write the record then.
    let menu_opens = writes.iter().position(|w| w.part == Part::Table)? + 1;
    let record = places.record.offset as usize..(places.record.offset + places.record.size) as usize;
    Some(Steps::new(writes, compared?, record)?.loose_from(menu_opens))
}
