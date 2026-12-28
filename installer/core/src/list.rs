//! The writes of an install, and their order.
use std::ops::Range;

use crate::bytes::padded;
use crate::check::{is_menu, is_our_loader, START_BYTES, TABLE_AT};
use crate::chip::FlashRange;
use crate::image::{self, Content};
use crate::install::{Built, InstallRefusal, Kept};
use crate::otadata::Otadata;
use crate::profile::Profile;
use crate::record::{self, Identity, Record};
use crate::table::{self, Partition};

const SECTOR: usize = 4096;
const SECTOR_BYTES: u32 = 4096;

/// A part of the flash that install writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// A firmware, into the first or the second slot of the new table.
    Firmware(u8),
    /// The entry that says which slot starts, and that slot.
    Choice(u8),
    /// The menu app.
    Menu,
    /// inkswitch's record.
    Record,
    /// The loader.
    Loader,
    /// The partition table.
    Table,
}

/// One write. It begins on a flash sector and fills whole ones.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Write {
    /// What it is.
    pub part: Part,
    /// Where it begins.
    pub offset: u32,
    /// What the flash holds there afterwards.
    pub bytes: Vec<u8>,
}

impl Write {
    /// The part of the flash that it fills.
    #[must_use]
    pub fn range(&self) -> Range<usize> {
        let begin = self.offset as usize;
        begin..begin + self.bytes.len()
    }

    /// Does what a chip does with it, to a flash in memory.
    ///
    /// Leaves the flash as it is if the write does not fit into it, which no write of a plan does.
    pub fn apply(&self, flash: &mut [u8]) {
        if let Some(place) = flash.get_mut(self.range()) {
            place.copy_from_slice(&self.bytes);
        }
    }
}

/// The parts of the flash that install reads or writes. nvs, littlefs and coredump are the firmwares' own.
pub(crate) struct Places {
    pub(crate) otadata: Partition,
    /// Offset and size of each slot as shipped.
    pub(crate) shipped: [(u32, u32); 2],
    pub(crate) slots: [Partition; 2],
    menu: Partition,
    record: Partition,
}

impl Places {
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
}

/// The order is the point: after each write there is a firmware that starts. plan.md has the reasons.
pub(crate) fn of(
    profile: &Profile,
    places: &Places,
    otadata: Otadata,
    built: &Built,
    firmwares: &[Firmware],
    kept: &[Kept],
    chosen: u8,
) -> Result<Vec<Write>, InstallRefusal> {
    let table = table::build(&profile.installed).ok_or(InstallRefusal::Profile)?;
    let mut slots = [Identity::default(), Identity::default()];
    for ((slot, firmware), kept) in slots.iter_mut().zip(firmwares).zip(kept) {
        // The menu app finds the version by itself, with the rules in profiles/firmwares.txt.
        *slot = Identity { name: kept.name.clone(), version: String::new(), sha256: firmware.sha256 };
    }
    let mut list = List { places, otadata, slots, writes: Vec::new() };

    if let [only] = firmwares {
        if only.from != 0 {
            list.add(Part::Firmware(0), places.slots[0].offset, only.bytes.to_vec());
        }
    }
    if list.otadata.slot() != Some(0) {
        list.choose(0)?;
    }
    // The second slot's new place runs through the start of its old one. From here on only the first firmware starts.
    if let [_, moved] = firmwares {
        list.add(Part::Firmware(1), places.slots[1].offset, moved.bytes.to_vec());
    }

    list.add(Part::Menu, places.menu.offset, menu(built, places)?);
    list.record(0, 0)?;

    // In between, our loader meets the shipped table, which it starts like any other loader. The other way round, the
    // shipped loader would meet our table, and nobody saw that.
    list.add(Part::Loader, 0, loader(built)?);
    list.add(Part::Table, TABLE_AT, table);

    if chosen != 0 {
        list.choose(chosen)?;
        list.record(chosen, 1)?;
    }
    Ok(list.writes)
}

struct List<'a> {
    places: &'a Places,
    /// As it is after the writes so far.
    otadata: Otadata,
    slots: [Identity; 2],
    writes: Vec<Write>,
}

impl List<'_> {
    fn add(&mut self, part: Part, offset: u32, bytes: Vec<u8>) {
        self.writes.push(Write { part, offset, bytes: padded(bytes, SECTOR) });
    }

    fn choose(&mut self, slot: u8) -> Result<(), InstallRefusal> {
        let (sector, bytes) = self.otadata.name(slot).ok_or(InstallRefusal::Profile)?;
        let offset = self.places.otadata.offset + if sector == 0 { 0 } else { SECTOR_BYTES };
        self.add(Part::Choice(slot), offset, bytes);
        Ok(())
    }

    /// The first one also clears the other sector, which holds a piece of the shipped second slot.
    fn record(&mut self, chosen: u8, sector: u32) -> Result<(), InstallRefusal> {
        let record = Record {
            sequence: sector + 1,
            chosen,
            layout_changed: false,
            otadata_seen: self.otadata.seen(),
            slots: self.slots.clone(),
            displaced: String::new(),
        };
        let mut bytes = padded(record::encode(&record).ok_or(InstallRefusal::Profile)?, SECTOR);
        if sector == 0 {
            bytes.resize(2 * SECTOR, 0xFF);
        }
        self.add(Part::Record, self.places.record.offset + sector * SECTOR_BYTES, bytes);
        Ok(())
    }
}

/// The whole place before the table, so that nothing of the shipped loader stays.
fn loader(built: &Built) -> Result<Vec<u8>, InstallRefusal> {
    let refused = InstallRefusal::Built(Part::Loader);
    if !is_our_loader(&built.loader) || !whole(&built.loader, TABLE_AT) {
        return Err(refused);
    }
    let mut bytes = built.loader.clone();
    bytes.resize(TABLE_AT as usize, 0xFF);
    Ok(bytes)
}

fn menu(built: &Built, places: &Places) -> Result<Vec<u8>, InstallRefusal> {
    match read(&built.menu, places.menu.size) {
        Some(image) if is_menu(&image) && whole(&built.menu, places.menu.size) => Ok(built.menu.clone()),
        _ => Err(InstallRefusal::Built(Part::Menu)),
    }
}

fn read(bytes: &[u8], room: u32) -> Option<image::Image> {
    let read = |at: u32, n: u32| bytes.get(at as usize..(at + n) as usize).map(<[u8]>::to_vec).ok_or(());
    match image::read(room, read) {
        Ok(Content::Image(image)) => Some(image),
        _ => None,
    }
}

fn whole(bytes: &[u8], room: u32) -> bool {
    read(bytes, room).is_some_and(|i| i.length as usize == bytes.len() && i.starts(bytes))
}
