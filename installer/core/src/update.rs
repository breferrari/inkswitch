//! How another build of inkswitch gets onto a reader that has one: its menu app and its loader, and nothing else.
use std::fmt;

use crate::apart::{self, Keeps, Pair};
use crate::backup::CheckedBackup;
use crate::check::{inside, START_BYTES};
use crate::chip::FlashRange;
use crate::held;
use crate::image::Content;
use crate::install::{same_settings, Built, InstallRefusal};
use crate::list::{self, Places};
use crate::profile::Profile;
use crate::report::{Layout, Refusal, Report};
use crate::restore::beyond_the_table;
use crate::steps::{Part, Steps, Write};

/// Why there is no plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateRefusal {
    /// `check` found these reasons not to write.
    Reader(Vec<Refusal>),
    /// inkswitch's partition table is not there.
    NoInkswitch,
    /// The build is none that an install would write either.
    Build(InstallRefusal),
    /// The flash is not as the profile says.
    Profile,
}

impl fmt::Display for UpdateRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Reader(why) => {
                let why: Vec<String> = why.iter().map(ToString::to_string).collect();
                f.write_str(&why.join(", and "))
            }
            Self::NoInkswitch => f.write_str("inkswitch is not on this reader. Install it first"),
            Self::Build(why) => why.fmt(f),
            Self::Profile => f.write_str("the flash is not as the profile says"),
        }
    }
}

impl std::error::Error for UpdateRefusal {}

/// The name of each firmware, if there is one, and whether it leaves a slot with the mark alone.
type Named = [(Option<String>, Keeps); 2];

/// What update would do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Update {
    /// What is written: only the parts that are not the build's already.
    pub steps: Steps,
    /// What does not start in the backup. If there is any, the backup is no way back to a reader that works.
    pub damaged: Vec<Part>,
    /// The two firmwares, if this marks their slots as read-only: the name of each, if there is one, and whether it leaves
    /// such a slot alone.
    pub apart: Option<Named>,
    /// What the two are to each other. `None` if there are not two, or if the slots are marked already.
    pub pair: Option<Pair>,
}

/// Whether this reader has a place for the two parts. One of them may be damaged: a cut leaves it like that, and this is
/// what mends it. Where the work goes on, the table may be in any state too.
///
/// # Errors
/// Says why not.
pub fn fits(reader: &Report, goes_on: bool) -> Result<(), UpdateRefusal> {
    let why = if goes_on { beyond_the_table(reader) } else { reader.refusals.clone() };
    if !why.is_empty() {
        return Err(UpdateRefusal::Reader(why));
    }
    if !reader.refusals.is_empty() {
        return Ok(());
    }
    if reader.layout != Some(Layout::Installed) {
        return Err(UpdateRefusal::NoInkswitch);
    }
    Ok(())
}

/// Whether an update may have to mark the slots on this reader, even where its loader and its menu app are there already. Only a
/// backup can say it.
#[must_use]
pub fn may_mark(reader: &Report) -> bool {
    let firmwares = reader.slots.iter().filter(|slot| matches!(slot.content, Content::Image(_))).count();
    reader.apart == Some(false) && firmwares == 2
}

/// The two parts of a build, in the order in which they are written. The loader comes last: without a menu app the loader
/// that is there still starts a firmware, and without a loader nothing starts.
///
/// # Errors
/// If a part is not whole, is for another chip, or does not fit into its place.
pub fn parts(profile: &Profile, built: &Built) -> Result<[Write; 2], UpdateRefusal> {
    let places = Places::of(profile).ok_or(UpdateRefusal::Profile)?;
    let menu = list::menu(profile, built, &places).map_err(UpdateRefusal::Build)?;
    let loader = list::loader(profile, built).map_err(UpdateRefusal::Build)?;
    Ok([Write::new(Part::Menu, places.menu.offset, menu), Write::new(Part::Loader, 0, loader)])
}

/// Plans an update. `backup` was made with inkswitch on the reader. `rules` is the text of `profiles/firmwares.txt`.
///
/// # Errors
/// Says why nothing may be written.
pub fn plan(profile: &Profile, backup: &CheckedBackup, built: &Built, rules: &str) -> Result<Update, UpdateRefusal> {
    let inside = inside(std::slice::from_ref(profile), &backup.chip, backup.flash().to_vec());
    fits(&inside, false)?;
    let parts = parts(profile, built)?;
    same_settings(profile, backup.flash(), &built.loader).map_err(UpdateRefusal::Build)?;
    let differs = |write: &Write| backup.flash().get(write.range()) != Some(write.bytes.as_slice());
    let mut writes: Vec<Write> = parts.into_iter().filter(differs).collect();

    // Not otadata, the slots and the record: they change as the reader is used, and no cut of this touches them.
    let places = Places::of(profile).ok_or(UpdateRefusal::Profile)?;
    let mark = apart::write(profile, backup.flash()).ok_or(UpdateRefusal::Profile)?;
    let two = mark.as_ref().and_then(|_| two(backup, &inside, &places, rules));
    let (apart, pair) = two.map_or((None, None), |(two, pair)| ((!pair.is_one()).then_some(two), Some(pair)));
    writes.extend(mark.filter(|_| apart.is_some()));
    let ranges = [(0, START_BYTES), (places.menu.offset, places.menu.size)];
    let compared: Option<Vec<FlashRange>> =
        ranges.into_iter().map(|(at, size)| FlashRange::new(at, size, profile.flash_bytes)).collect();
    let steps = compared.and_then(|compared| Steps::new(writes, compared, 0..0)).ok_or(UpdateRefusal::Profile)?;
    let damaged = list::damaged(profile, backup.flash(), &places);
    // With a damaged loader nothing starts before the list is done.
    let nothing_until = if damaged.contains(&Part::Loader) { steps.count() } else { 0 };
    Ok(Update { steps: steps.nothing_until(nothing_until), damaged, apart, pair })
}

/// What is in the two slots, if both hold something whole. Whether it is one firmware goes by what the images say and not by the
/// names in the menu, which are the owner's.
fn two(backup: &CheckedBackup, inside: &Report, places: &Places, rules: &str) -> Option<(Named, Pair)> {
    let known = held::latest(backup.part(places.record.offset, places.record.size)?);
    let one = |slot: u8| {
        let content = inside.slots.get(usize::from(slot))?;
        let whole = held::whole(backup, places, &content.content, slot)?;
        Some((held::name(slot, content, known.as_ref(), backup, places, rules), whole.bytes))
    };
    let (first, second) = (one(0)?, one(1)?);
    let pair = Pair::of([&first.1, &second.1], rules);
    Some(([first, second].map(|(name, bytes)| (name, Keeps::of(&bytes))), pair))
}
