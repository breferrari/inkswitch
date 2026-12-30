//! How another build of inkswitch gets onto a reader that has one: its menu app and its loader, and nothing else.
use std::fmt;

use crate::backup::CheckedBackup;
use crate::check::{inside, START_BYTES};
use crate::chip::FlashRange;
use crate::install::{same_settings, Built, InstallRefusal};
use crate::list::{self, Places};
use crate::profile::Profile;
use crate::report::{Layout, Refusal, Report};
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

/// What update would do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Update {
    /// What is written: only the parts that are not the build's already.
    pub steps: Steps,
    /// What does not start in the backup. If there is any, the backup is no way back to a reader that works.
    pub damaged: Vec<Part>,
}

/// Whether this reader has a place for the two parts. One of them may be damaged: a cut leaves it like that, and this is
/// what mends it.
///
/// # Errors
/// Says why not.
pub fn fits(reader: &Report) -> Result<(), UpdateRefusal> {
    if !reader.refusals.is_empty() {
        return Err(UpdateRefusal::Reader(reader.refusals.clone()));
    }
    if reader.layout != Some(Layout::Installed) {
        return Err(UpdateRefusal::NoInkswitch);
    }
    Ok(())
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

/// Plans an update. `backup` was made with inkswitch on the reader.
///
/// # Errors
/// Says why nothing may be written.
pub fn plan(profile: &Profile, backup: &CheckedBackup, built: &Built) -> Result<Update, UpdateRefusal> {
    fits(&inside(std::slice::from_ref(profile), &backup.chip, backup.flash().to_vec()))?;
    let parts = parts(profile, built)?;
    same_settings(profile, backup.flash(), &built.loader).map_err(UpdateRefusal::Build)?;
    let differs = |write: &Write| backup.flash().get(write.range()) != Some(write.bytes.as_slice());
    let writes = parts.into_iter().filter(differs).collect();

    // Not otadata, the slots and the record: they change as the reader is used, and no cut of this touches them.
    let places = Places::of(profile).ok_or(UpdateRefusal::Profile)?;
    let ranges = [(0, START_BYTES), (places.menu.offset, places.menu.size)];
    let compared: Option<Vec<FlashRange>> =
        ranges.into_iter().map(|(at, size)| FlashRange::new(at, size, profile.flash_bytes)).collect();
    let steps = compared.and_then(|compared| Steps::new(writes, compared, 0..0)).ok_or(UpdateRefusal::Profile)?;
    let damaged = list::damaged(profile, backup.flash(), &places);
    Ok(Update { steps: steps.with_damaged_loader(damaged.contains(&Part::Loader)), damaged })
}
