use std::fmt;

use crate::apart::{Keeps, Pair};
use crate::backup::CheckedBackup;
use crate::check::{inside, START_BYTES};
use crate::chip::{id_of, FlashRange};
use crate::image::{self, Content};
use crate::list::{Firmware, Places};
use crate::names;
use crate::otadata::Otadata;
use crate::profile::Profile;
use crate::report::{Layout, Loader, Report};
pub use crate::settings::Settings;
use crate::setup::{on_sold, Sold, Standing};
use crate::steps::{Part, Steps};

/// What inkswitch's own build gives.
pub struct Built {
    /// The loader's image.
    pub loader: Vec<u8>,
    /// The menu app's image.
    pub menu: Vec<u8>,
}

/// Why there is no plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstallRefusal {
    /// `check` found a reason not to write, on the reader or in the backup.
    Checked,
    /// The backup is of another model than the reader.
    OtherModel,
    /// The backup holds inkswitch's loader or table. After an install that was cut off, a new backup looks like this.
    BackupHasInkswitch,
    /// The backup holds no whole loader.
    NoLoader,
    /// No slot holds a whole firmware.
    NoFirmware,
    /// The firmware in this slot of the backup, 0 or 1, is longer than the new slots.
    TooLong {
        /// The slot it is in, 0 or 1.
        from: u8,
        /// Its length.
        bytes: u32,
        /// What a new slot holds.
        room: u32,
    },
    /// The update in this slot of the backup has not said yet that it works.
    OnTrial(u8),
    /// There has to be one name for each firmware.
    NameCount(usize),
    /// A name has 1 to 32 characters of plain ASCII, or the menu cannot show it.
    Name(String),
    /// The loader or the menu app of this build is not one, or does not fit.
    Built(Part),
    /// The loader of the backup and ours have other flash settings in their headers. The reader is known to start with
    /// those of the first one only.
    Settings(Settings, Settings),
    /// Nothing else would start while this slot, 0 or 1, is written. An install brings no firmware, so only a set-up says it.
    NothingElse(u8),
    /// The profile's two tables differ in a place that has to stay, or the flash is not as the profile says.
    Profile,
}

impl fmt::Display for InstallRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let place = |slot: &u8| if *slot == 0 { "first" } else { "second" };
        match self {
            Self::Checked => f.write_str("check found a reason not to write to this reader"),
            Self::OtherModel => f.write_str("the backup is of another model"),
            Self::BackupHasInkswitch => f.write_str(
                "this backup was made with inkswitch on the reader. Use the one from before the install. After an \
                 install that was cut off, run it again with the same backup",
            ),
            Self::NoLoader => f.write_str("the backup holds no whole loader"),
            Self::NoFirmware => f.write_str("neither slot holds a whole firmware"),
            Self::TooLong { from, bytes, room } => write!(
                f,
                "the firmware in the {} slot has {bytes} bytes, and a slot of inkswitch holds {room}",
                place(from)
            ),
            Self::OnTrial(slot) => write!(
                f,
                "the update in the {} slot has not said yet that it works. Start it once, and make a new backup",
                place(slot)
            ),
            Self::NameCount(want) => write!(f, "there have to be {want} names, one for each firmware"),
            Self::Name(name) => write!(f, "{name:?} is no name that the menu can show: 1 to 32 plain characters"),
            Self::Built(_) => f.write_str("this build of inkswitch is not whole"),
            Self::Settings(shipped, ours) => write!(
                f,
                "the reader's loader has the flash settings {shipped}, and this build's has {ours}. The reader is only \
                 known to start with its own"
            ),
            Self::NothingElse(slot) => write!(f, "nothing else would start while the {} slot is written", place(slot)),
            Self::Profile => f.write_str("the profile does not fit the backup"),
        }
    }
}

impl std::error::Error for InstallRefusal {}

/// A firmware that stays, and where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    /// Its name in the menu.
    pub name: String,
    /// Its slot in the backup, 0 or 1.
    pub from: u8,
    /// Its slot afterwards.
    pub to: u8,
    /// Whether it leaves a slot alone that is marked as read-only, as both are where two stay.
    pub keeps: Keeps,
}

/// What install would do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    /// Each firmware that stays.
    pub kept: Vec<Kept>,
    /// The slots of the backup whose content is not whole. ESP-IDF's loader would not start it, and a write may go over it: the owner has to be told.
    pub broken: Vec<u8>,
    /// Which of the new slots starts, 0 or 1.
    pub chosen: u8,
    /// The original loader and table, to be saved before the first write.
    pub originals: Vec<u8>,
    /// What is written.
    pub steps: Steps,
    /// Whether both slots are marked as read-only.
    pub apart: bool,
    /// What the two firmwares are to each other. `None` if there is only one.
    pub pair: Option<Pair>,
}

/// Each whole firmware of the backup, in the order that [`plan`] wants the names in: its slot, 0 or 1, and a name to
/// suggest, if there is one. `rules` is the text of `profiles/firmwares.txt`.
///
/// # Errors
/// Says why nothing may be written.
pub fn firmwares(
    profile: &Profile,
    reader: &Report,
    backup: &CheckedBackup,
    rules: &str,
) -> Result<Vec<(u8, Option<String>)>, InstallRefusal> {
    let (_, found, _) = look_for_one(profile, reader, backup)?;
    Ok(found.iter().map(|f| (f.from, names::suggest(f.name.as_deref(), f.bytes, rules).filter(|n| shown(n)))).collect())
}

/// Whether the menu can show it.
pub(crate) fn shown(name: &str) -> bool {
    (1..=32).contains(&name.len()) && name.bytes().all(|b| (b' '..=b'~').contains(&b)) && name.trim() == name
}

pub(crate) type Look<'a> = (Places, Vec<Firmware<'a>>, Vec<u8>);

/// The same as [`look`], for what brings no firmware of its own.
fn look_for_one<'a>(profile: &Profile, reader: &Report, backup: &'a CheckedBackup) -> Result<Look<'a>, InstallRefusal> {
    let found = look(profile, reader, backup)?;
    if found.1.is_empty() {
        return Err(InstallRefusal::NoFirmware);
    }
    Ok(found)
}

/// What the backup holds, if inkswitch may come to this reader. There may be no whole firmware in it.
pub(crate) fn look<'a>(
    profile: &Profile,
    reader: &Report,
    backup: &'a CheckedBackup,
) -> Result<Look<'a>, InstallRefusal> {
    let inside = inside(std::slice::from_ref(profile), &backup.chip, backup.flash().to_vec());
    if !reader.refusals.is_empty() || !inside.refusals.is_empty() {
        return Err(InstallRefusal::Checked);
    }
    if [&reader.model, &inside.model].iter().any(|m| m.as_ref() != Some(&profile.model))
        || backup.model != profile.model
    {
        return Err(InstallRefusal::OtherModel);
    }
    if inside.layout != Some(Layout::Shipped) || inside.loader == Some(Loader::Ours) {
        return Err(InstallRefusal::BackupHasInkswitch);
    }
    if inside.loader == Some(Loader::Broken) {
        return Err(InstallRefusal::NoLoader);
    }
    let places = Places::of(profile).ok_or(InstallRefusal::Profile)?;
    // An install that was cut off early leaves the shipped loader and table, and a damaged second slot. What gives it
    // away is an app at the new place of that slot, which is inside the first one as shipped.
    if backup.part(places.slots[1].offset, 48).is_some_and(image::begins) {
        return Err(InstallRefusal::BackupHasInkswitch);
    }
    let (firmwares, broken) = whole_firmwares(backup, &inside, &places)?;
    Ok((places, firmwares, broken))
}

/// Plans an install. `reader` is what `check` found on the reader, and `names` has one for each firmware that the backup
/// holds, in the order of its slots. `rules` is the text of `profiles/firmwares.txt`.
///
/// # Errors
/// Says why nothing may be written.
pub fn plan(
    profile: &Profile,
    reader: &Report,
    backup: &CheckedBackup,
    built: &Built,
    names: &[String],
    rules: &str,
) -> Result<Plan, InstallRefusal> {
    let (places, firmwares, broken) = look_for_one(profile, reader, backup)?;
    if names.len() != firmwares.len() {
        return Err(InstallRefusal::NameCount(firmwares.len()));
    }
    if let Some(name) = names.iter().find(|n| !shown(n)) {
        return Err(InstallRefusal::Name(name.clone()));
    }
    let bytes = backup.part(places.otadata.offset, places.otadata.size).ok_or(InstallRefusal::Profile)?;
    let otadata = Otadata::read(bytes).ok_or(InstallRefusal::Profile)?;
    if let Some(slot) = otadata.slot().filter(|_| otadata.on_trial()) {
        return Err(InstallRefusal::OnTrial(slot));
    }

    // One firmware ends in the first slot, wherever it was: the place it comes from stays whole until it is there.
    let to = |i: usize| u8::from(i == 1);
    let kept: Vec<Kept> = firmwares
        .iter()
        .zip(names)
        .enumerate()
        .map(|(i, (f, n))| Kept { name: n.clone(), from: f.from, to: to(i), keeps: Keeps::of(f.bytes) })
        .collect();
    // What starts today still does. With no entry that counts, that is the first one that starts.
    let chosen = kept.iter().find(|k| Some(k.from) == otadata.slot()).map_or(0, |k| k.to);
    // A single firmware gets its name wherever it was.
    let name = |to: u8| kept.iter().find(|k| k.to == to).map(|k| k.name.clone()).unwrap_or_default();
    let is_there = |slot: &u8| firmwares.iter().any(|f| f.from == *slot);
    let runs = otadata.slot().filter(is_there).unwrap_or(u8::from(!is_there(&0)));
    let standing = [Standing::Runs; 2]; // an install does not tell
    let names = [name(0), name(1)];
    let pair = match firmwares.as_slice() {
        [a, b] => Some(Pair::of([a.bytes, b.bytes], rules)),
        _ => None,
    };
    let sold = Sold {
        profile,
        places: &places,
        otadata,
        built,
        firmwares: &firmwares,
        names,
        standing,
        unnamed: [false; 2],
        runs: Some(runs),
        is_one: pair.as_ref().is_some_and(Pair::is_one),
    };
    let mut order = on_sold(&sold, [None, None])?;
    if chosen != 0 {
        order.choose(chosen).map_err(|_| InstallRefusal::Profile)?;
    }
    let apart = order.apart;
    let writes = order.list.writes;
    let originals = backup.part(0, START_BYTES).ok_or(InstallRefusal::Profile)?.to_vec();
    let compared: Option<Vec<FlashRange>> = places.compared(profile.flash_bytes).into_iter().collect();
    let compared = compared.ok_or(InstallRefusal::Profile)?;
    let steps = Steps::new(writes, compared, 0..0).ok_or(InstallRefusal::Profile)?;
    same_settings(profile, &originals, &built.loader)?;
    Ok(Plan { kept, broken, chosen, originals, steps, apart, pair })
}

/// Whether a build's loader has the flash settings of the one that is there. One without an image's first
/// byte says none.
pub(crate) fn same_settings(profile: &Profile, there: &[u8], loader: &[u8]) -> Result<(), InstallRefusal> {
    let there = Settings::of(there).filter(|_| there.first() == Some(&image::MAGIC));
    let ours = Settings::of(loader);
    if ours.is_none_or(|s| s.flash_bytes() < Some(profile.flash_bytes)) {
        return Err(InstallRefusal::Built(Part::Loader));
    }
    match there.zip(ours).filter(|(there, ours)| there != ours) {
        Some((there, ours)) => Err(InstallRefusal::Settings(there, ours)),
        None => Ok(()),
    }
}

/// The whole firmwares of the backup, and the slots with something that is not whole.
fn whole_firmwares<'a>(
    backup: &'a CheckedBackup,
    inside: &Report,
    places: &Places,
) -> Result<(Vec<Firmware<'a>>, Vec<u8>), InstallRefusal> {
    let (mut whole, mut broken) = (Vec::new(), Vec::new());
    let chip = id_of(&backup.chip);
    for (from, (slot, place)) in (0u8..).zip(inside.slots.iter().zip(places.shipped)) {
        let image = match &slot.content {
            Content::None => continue,
            Content::Image(image) if backup.part(place.0, image.length).is_some_and(|b| image.starts(b, chip)) => image,
            _ => {
                broken.push(from);
                continue;
            }
        };
        if let Some(slot) = places.slots.iter().find(|s| image.length > s.size) {
            return Err(InstallRefusal::TooLong { from, bytes: image.length, room: slot.size });
        }
        let bytes = backup.part(place.0, image.length).ok_or(InstallRefusal::Profile)?;
        let details = image.details.as_ref().map(|d| (d.name.clone(), d.version.clone()));
        let (name, version) = details.unzip();
        whole.push(Firmware { from, bytes, sha256: image.sha256.unwrap_or_default(), name, version });
    }
    Ok((whole, broken))
}
