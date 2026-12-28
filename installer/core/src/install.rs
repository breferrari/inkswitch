use std::fmt;
use std::ops::Range;

use crate::backup::{BackupFault, Description, Hashes};
use crate::check::{inside, START_BYTES};
use crate::chip::FlashRange;
use crate::image::{self, Content};
use crate::list::{self, Firmware, Places};
pub use crate::list::{Part, Write};
use crate::names;
use crate::otadata::Otadata;
use crate::profile::Profile;
use crate::report::{Layout, Loader, Report};
pub use crate::settings::Settings;

/// A backup that is the one its description describes.
pub struct CheckedBackup {
    flash: Vec<u8>,
    chip: String,
    model: String,
}

impl CheckedBackup {
    /// # Errors
    /// Says why the file does not pass.
    pub fn new(description: &Description, flash: Vec<u8>) -> Result<Self, BackupFault> {
        description.compare(&Hashes::of(&flash))?;
        Ok(Self { flash, chip: description.chip.clone(), model: description.model.clone() })
    }

    /// The bytes at a range of the flash. Empty if the backup is shorter.
    #[must_use]
    pub fn bytes(&self, range: FlashRange) -> &[u8] {
        self.part(range.offset(), range.length()).unwrap_or_default()
    }

    fn part(&self, offset: u32, length: u32) -> Option<&[u8]> {
        self.flash.get(offset as usize..offset.checked_add(length)? as usize)
    }
}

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
    TooLong(u8),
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
            Self::TooLong(slot) => write!(f, "the firmware in the {} slot is too long for the new slots", place(slot)),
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
}

/// What install would do. It gives its writes only for a yes.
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
    /// The firmware that is in the first slot when a second one moves. It has to be whole then, because until the end of
    /// the list nothing else can start.
    pub first: Piece,
    writes: Vec<Write>,
    compared: Vec<FlashRange>,
}

/// Bytes and their place in the flash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece {
    /// Where they begin.
    pub offset: u32,
    /// What they are.
    pub bytes: Vec<u8>,
}

impl Plan {
    /// The writes, in their order, for what the owner typed after they saw the plan. `None` if it is no yes.
    #[must_use]
    pub fn writes(&self, typed: &str) -> Option<&[Write]> {
        is_yes(typed).then_some(self.writes.as_slice())
    }

    /// The ranges that [`Plan::done`] looks at: all that install reads or writes. nvs, littlefs and coredump are not in
    /// them, because a firmware may have changed its own partitions since the backup.
    #[must_use]
    pub fn compared(&self) -> &[FlashRange] {
        &self.compared
    }

    /// Where to go on: how many writes are done already. 0 for a reader that is as the backup has it, and `None` for one
    /// that is neither that nor what a cut of this very plan leaves: then somebody else wrote to it since.
    ///
    /// `reader` is as long as the flash, and only its bytes in [`Plan::compared`] count.
    #[must_use]
    pub fn done(&self, backup: &CheckedBackup, reader: &[u8]) -> Option<usize> {
        let own = self.compared.iter().map(|r| r.offset() as usize..(r.offset() + r.length()) as usize);
        let own: Vec<Range<usize>> = own.collect();
        if reader.len() != backup.flash.len() {
            return None;
        }
        let same = |flash: &[u8], but: &Range<usize>| {
            own.iter().all(|r| {
                let left = r.start..r.end.min(but.start).max(r.start);
                let right = r.start.max(but.end).min(r.end)..r.end;
                [left, right].into_iter().all(|p| flash.get(p.clone()) == reader.get(p))
            })
        };
        // A write that was cut leaves anything in its own place, and the rest as it was before it.
        let mut flash = backup.flash.clone();
        let mut found = None;
        for (i, write) in self.writes.iter().enumerate() {
            if same(&flash, &write.range()) {
                found = Some(i);
            }
            write.apply(&mut flash);
        }
        if same(&flash, &(0..0)) {
            Some(self.writes.len())
        } else {
            found
        }
    }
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
    let (_, found, _) = look(profile, reader, backup)?;
    Ok(found.iter().map(|f| (f.from, names::suggest(f.name.as_deref(), f.bytes, rules).filter(|n| shown(n)))).collect())
}

/// Whether what the owner typed is the yes that a write needs.
#[must_use]
pub fn is_yes(typed: &str) -> bool {
    typed.trim().eq_ignore_ascii_case("yes")
}

/// Whether the menu can show it.
fn shown(name: &str) -> bool {
    (1..=32).contains(&name.len()) && name.bytes().all(|b| (b' '..=b'~').contains(&b)) && name.trim() == name
}

type Look<'a> = (Places, Vec<Firmware<'a>>, Vec<u8>);

/// What the backup holds, if an install may begin from it on this reader.
fn look<'a>(profile: &Profile, reader: &Report, backup: &'a CheckedBackup) -> Result<Look<'a>, InstallRefusal> {
    let inside = inside(std::slice::from_ref(profile), &backup.chip, backup.flash.clone());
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
/// holds, in the order of its slots.
///
/// # Errors
/// Says why nothing may be written.
pub fn plan(
    profile: &Profile,
    reader: &Report,
    backup: &CheckedBackup,
    built: &Built,
    names: &[String],
) -> Result<Plan, InstallRefusal> {
    let (places, firmwares, broken) = look(profile, reader, backup)?;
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
        .map(|(i, (f, n))| Kept { name: n.clone(), from: f.from, to: to(i) })
        .collect();
    // What starts today still does. With no entry that counts, that is the first one that starts.
    let chosen = kept.iter().find(|k| Some(k.from) == otadata.slot()).map_or(0, |k| k.to);
    let writes = list::of(profile, &places, otadata, built, &firmwares, &kept, chosen)?;
    let originals = backup.part(0, START_BYTES).ok_or(InstallRefusal::Profile)?.to_vec();
    let compared: Option<Vec<FlashRange>> = places.compared(profile.flash_bytes).into_iter().collect();
    let compared = compared.ok_or(InstallRefusal::Profile)?;
    // Whatever the list says: nothing outside of what was compared is ever written.
    let inside = |w: &Write| {
        let range = w.range();
        let shared = |r: &FlashRange| {
            let end = (r.offset() + r.length()) as usize;
            range.end.min(end).saturating_sub(range.start.max(r.offset() as usize))
        };
        compared.iter().map(shared).sum::<usize>() == range.len()
    };
    if !writes.iter().all(inside) {
        return Err(InstallRefusal::Profile);
    }
    let first =
        Piece { offset: places.slots[0].offset, bytes: firmwares.first().map_or(Vec::new(), |f| f.bytes.to_vec()) };
    let (shipped, ours) = (Settings::of(&originals), Settings::of(&built.loader));
    if ours.is_none_or(|s| s.flash_bytes() < Some(profile.flash_bytes)) {
        return Err(InstallRefusal::Built(Part::Loader));
    }
    if let Some((shipped, ours)) = shipped.zip(ours).filter(|(shipped, ours)| shipped != ours) {
        return Err(InstallRefusal::Settings(shipped, ours));
    }
    Ok(Plan { kept, broken, chosen, originals, first, writes, compared })
}

/// The whole firmwares of the backup, and the slots with something that is not whole.
fn whole_firmwares<'a>(
    backup: &'a CheckedBackup,
    inside: &Report,
    places: &Places,
) -> Result<(Vec<Firmware<'a>>, Vec<u8>), InstallRefusal> {
    let (mut whole, mut broken) = (Vec::new(), Vec::new());
    for (from, (slot, place)) in (0u8..).zip(inside.slots.iter().zip(places.shipped)) {
        let image = match &slot.content {
            Content::None => continue,
            Content::Image(image) if backup.part(place.0, image.length).is_some_and(|b| image.starts(b)) => image,
            _ => {
                broken.push(from);
                continue;
            }
        };
        if places.slots.iter().any(|s| image.length > s.size) {
            return Err(InstallRefusal::TooLong(from));
        }
        let bytes = backup.part(place.0, image.length).ok_or(InstallRefusal::Profile)?;
        let name = image.details.as_ref().map(|d| d.name.clone());
        whole.push(Firmware { from, bytes, sha256: image.sha256.unwrap_or_default(), name });
    }
    if whole.is_empty() {
        return Err(InstallRefusal::NoFirmware);
    }
    Ok((whole, broken))
}
