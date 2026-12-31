//! The places that the writes go to, and inkswitch's own parts.

use std::ops::Range;

use crate::check::{is_menu, is_our_loader, START_BYTES, TABLE_AT};
use crate::chip::{id_of, FlashRange};
use crate::image::{self, Content};
use crate::install::{Built, InstallRefusal};
use crate::otadata::Otadata;
use crate::profile::Profile;
use crate::steps::{Part, Write};
use crate::table::Partition;

const SECTOR_BYTES: u32 = 4096;

/// The parts of the flash that install reads or writes. nvs, littlefs and coredump are the firmwares' own.
pub(crate) struct Places {
    pub(crate) otadata: Partition,
    /// Offset and size of each slot as shipped.
    pub(crate) shipped: [(u32, u32); 2],
    pub(crate) slots: [Partition; 2],
    pub(crate) menu: Partition,
    pub(crate) record: Partition,
}

impl Places {
    /// What a change of a reader with inkswitch may touch: what starts, the slots, the record, and the table for its mark.
    pub(crate) fn changed(&self) -> [(u32, u32); 5] {
        let [otadata, first, second, record] =
            [&self.otadata, &self.slots[0], &self.slots[1], &self.record].map(|p| (p.offset, p.size));
        [otadata, first, second, record, (TABLE_AT, SECTOR_BYTES)]
    }

    /// `None` if a part is missing, or if the first slot or otadata is not in the same place in both tables: then the
    /// flash between two steps would not start.
    pub(crate) fn of(profile: &Profile) -> Option<Self> {
        let find = |kind, subtype| profile.installed.iter().find(|p| (p.kind, p.subtype) == (kind, subtype)).cloned();
        let shipped = |p: &Partition| profile.shipped.iter().find(|s| s.0 == p.label).map(|s| (s.1, s.2));
        let (otadata, slots) = (find(1, 0)?, [find(0, 0x10)?, find(0, 0x11)?]);
        let places = Self {
            shipped: [shipped(&slots[0])?, shipped(&slots[1])?],
            menu: find(0, 0)?,
            record: find(1, 0x40)?,
            otadata,
            slots,
        };
        let same = shipped(&places.otadata)? == (places.otadata.offset, places.otadata.size)
            && places.shipped[0].0 == places.slots[0].offset;
        same.then_some(places)
    }

    /// Loader and table, otadata, and the slots as shipped, in whose end the menu app and the record lie.
    pub(crate) fn compared(&self, flash_size: u32) -> [Option<FlashRange>; 4] {
        [(0, START_BYTES), (self.otadata.offset, self.otadata.size), self.shipped[0], self.shipped[1]]
            .map(|(at, size)| FlashRange::new(at, size, flash_size))
    }
}

/// A firmware of the backup.
pub(crate) struct Firmware<'a> {
    pub(crate) from: u8,
    pub(crate) bytes: &'a [u8],
    pub(crate) sha256: [u8; 32],
    /// The project's name in its app description.
    pub(crate) name: Option<String>,
    /// The version there.
    pub(crate) version: Option<String>,
}

/// Lets otadata name `slot`. `None` if it is at its end.
pub(crate) fn choice(places: &Places, otadata: &mut Otadata, slot: u8) -> Option<Write> {
    let (sector, bytes) = otadata.name(slot)?;
    Some(Write::new(Part::Choice(slot), places.otadata.offset + if sector == 0 { 0 } else { SECTOR_BYTES }, bytes))
}

/// The whole place before the table, so that nothing of the shipped loader stays.
pub(crate) fn loader(profile: &Profile, built: &Built) -> Result<Vec<u8>, InstallRefusal> {
    let refused = InstallRefusal::Built(Part::Loader);
    if !is_our_loader(&built.loader) || !whole(profile, &built.loader, TABLE_AT) {
        return Err(refused);
    }
    let mut bytes = built.loader.clone();
    bytes.resize(TABLE_AT as usize, 0xFF);
    Ok(bytes)
}

/// The model that a menu app was built for, as the first line of its log has it: `menu/main/menu_main.c`. `None` for one from before it
/// said so.
fn built_for(menu: &[u8]) -> Option<String> {
    const SAYS: &[u8] = b"inkswitch boot menu for the ";
    let at = menu.windows(SAYS.len()).position(|w| w == SAYS)? + SAYS.len();
    let model: Vec<u8> = menu.iter().skip(at).take_while(|b| (b' '..=b'~').contains(b)).copied().collect();
    String::from_utf8(model).ok()
}

pub(crate) fn menu(profile: &Profile, built: &Built, places: &Places) -> Result<Vec<u8>, InstallRefusal> {
    if let Some(other) = built_for(&built.menu).filter(|model| *model != profile.model) {
        return Err(InstallRefusal::MenuOfAnother(other));
    }
    match read(&built.menu, places.menu.size) {
        Some(image) if is_menu(&image) && whole(profile, &built.menu, places.menu.size) => Ok(built.menu.clone()),
        _ => Err(InstallRefusal::Built(Part::Menu)),
    }
}

/// Which of the two parts on a flash a loader would not start, or are not inkswitch's.
pub(crate) fn damaged(profile: &Profile, flash: &[u8], places: &Places) -> Vec<Part> {
    let at = |range: Range<usize>| flash.get(range).unwrap_or_default();
    let menu = places.menu.offset as usize..(places.menu.offset + places.menu.size) as usize;
    let starts = |bytes: &[u8], room: u32| {
        let image = read(bytes, room)?;
        let whole = image.starts(bytes.get(..image.length as usize)?, id_of(&profile.chip));
        whole.then_some(image)
    };
    let loader = at(0..TABLE_AT as usize);
    let parts = [
        (Part::Menu, starts(at(menu), places.menu.size).is_some_and(|image| is_menu(&image))),
        (Part::Loader, starts(loader, TABLE_AT).is_some() && is_our_loader(loader)),
    ];
    parts.into_iter().filter(|(_, whole)| !whole).map(|(part, _)| part).collect()
}

fn read(bytes: &[u8], room: u32) -> Option<image::Image> {
    let read = |at: u32, n: u32| bytes.get(at as usize..(at + n) as usize).map(<[u8]>::to_vec).ok_or(());
    match image::read(room, read) {
        Ok(Content::Image(image)) => Some(image),
        _ => None,
    }
}

fn whole(profile: &Profile, bytes: &[u8], room: u32) -> bool {
    read(bytes, room).is_some_and(|i| i.length as usize == bytes.len() && i.starts(bytes, id_of(&profile.chip)))
}
