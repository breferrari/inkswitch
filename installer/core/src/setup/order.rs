//! The order of the writes: after each of them something whole starts, but after those of the loader and the table.
//!
//! The firmware that starts meanwhile is the anchor. A write goes to the other slot, and then that one can be the anchor.
//! On a reader on which nothing starts there is no anchor until the first new firmware can start. There otadata names its slot
//! before it comes: the menu app starts by itself only what otadata names.
use crate::apart;
use crate::held::List;
use crate::install::{Built, InstallRefusal};
use crate::list::{self, Firmware, Places};
use crate::otadata::Otadata;
use crate::profile::Profile;
use crate::record::{Identity, Record};
use crate::steps::{Part, Piece, Write};
use crate::table;

/// What is known of the firmware that starts after a cut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// It is the one that starts on the reader now, in its place or moved with its slot.
    Runs,
    /// The one that starts now, copied into the other slot, because nothing else could start meanwhile.
    Copied,
    /// otadata named its slot before the one that starts now. After an update that is the version before, and it meets
    /// settings that the later one wrote.
    Before,
    /// Nothing says that it ever ran on this reader.
    Unnamed,
    /// It comes with this list. It is whole, and that is all that is known.
    New,
}

/// The firmware that starts if a write is cut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Anchor {
    /// Its slot, 0 or 1.
    pub slot: u8,
    /// What is known of it.
    pub standing: Standing,
}

/// A firmware that comes, with its name.
pub(crate) struct New<'a> {
    pub(crate) bytes: &'a [u8],
    pub(crate) is: Identity,
}

/// What a slot holds, as the list goes on.
#[derive(Clone)]
pub(crate) struct Whole {
    pub(crate) piece: Piece,
    pub(crate) standing: Standing,
}

/// A list in the making, and what starts after a cut in each of its writes.
pub(crate) struct Order<'a> {
    pub(crate) list: List<'a>,
    /// One for each write. `None` where nothing starts, because nothing did before.
    pub(crate) anchors: Vec<Option<Anchor>>,
    /// Each firmware that a record of the list names to start.
    pub(crate) recorded: Vec<Anchor>,
    pub(crate) slots: [Option<Whole>; 2],
    /// The slots with a firmware that no record may name to start. It can still be the anchor: the loader goes by otadata.
    pub(crate) unnamed: [bool; 2],
    /// Whether the table that is written marks both slots as read-only.
    pub(crate) apart: bool,
    now: Option<Anchor>,
}

/// Why the list cannot go on.
pub(crate) enum Stuck {
    /// Nothing whole would start while this slot, 0 or 1, is written.
    NothingElse(u8),
    /// This slot, 0 or 1, is to start and holds nothing.
    NothingToStart(u8),
    /// otadata or the record is at its end, or the profile does not fit.
    Profile,
}

impl<'a> Order<'a> {
    /// `runs` is the slot that starts now. It is whole. `None` if neither is.
    pub(crate) fn new(list: List<'a>, slots: [Option<Whole>; 2], runs: Option<u8>) -> Self {
        Self {
            list,
            anchors: Vec::new(),
            recorded: Vec::new(),
            slots,
            unnamed: [false; 2],
            apart: false,
            now: runs.map(|slot| Anchor { slot, standing: Standing::Runs }),
        }
    }

    fn whole(&self, slot: u8) -> Option<&Whole> {
        self.slots.get(usize::from(slot))?.as_ref()
    }

    /// Whether otadata names this slot already, and not for a trial.
    fn is_named(&self, slot: u8) -> bool {
        self.list.otadata.slot() == Some(slot) && !self.list.otadata.on_trial()
    }

    /// Lets otadata alone name a slot, unless it does.
    fn name(&mut self, slot: u8) -> Result<(), Stuck> {
        if !self.is_named(slot) {
            let write = list::choice(self.list.places, &mut self.list.otadata, slot).ok_or(Stuck::Profile)?;
            self.list.writes.push(write);
            self.mark();
        }
        Ok(())
    }

    /// Whatever was written since is cut with the anchor of now.
    fn mark(&mut self) {
        self.anchors.resize(self.list.writes.len(), self.now);
    }

    fn write(&mut self, part: Part, offset: u32, bytes: Vec<u8>, needs: Option<Piece>) {
        self.list.writes.push(Write { needs, ..Write::new(part, offset, bytes) });
        self.mark();
    }

    /// Lets otadata name a slot, and the record, if there is one.
    pub(crate) fn choose(&mut self, slot: u8) -> Result<(), Stuck> {
        let next = Anchor { slot, standing: self.whole(slot).ok_or(Stuck::NothingElse(1 - slot))?.standing };
        self.list.choose(slot).ok_or(Stuck::Profile)?;
        // The first write is the one that changes it.
        self.anchors.push(self.now);
        self.now = Some(next);
        self.note();
        Ok(())
    }

    fn note(&mut self) {
        self.mark();
        let named = self.list.record.as_ref().map(|(_, record)| record.chosen);
        if let Some((slot, whole)) = named.and_then(|slot| Some((slot, self.whole(slot)?))) {
            self.recorded.push(Anchor { slot, standing: whole.standing });
        }
    }

    pub(crate) fn note_alone(&mut self) -> Result<(), Stuck> {
        self.list.note_alone().ok_or(Stuck::Profile)?;
        self.note();
        Ok(())
    }

    /// Puts a firmware into a slot of inkswitch's table, while the other one starts. Where nothing starts, it is the first that does.
    pub(crate) fn put(&mut self, slot: u8, new: &New) -> Result<(), Stuck> {
        let other = 1u8.checked_sub(slot).ok_or(Stuck::Profile)?;
        let needs = self.whole(other).map(|w| w.piece.clone());
        let is_first = needs.is_none();
        if is_first && self.now.is_some() {
            return Err(Stuck::NothingElse(slot));
        }
        if let Some((_, record)) = &mut self.list.record {
            // Both slots get what the owner wants in them, so no firmware is missing any more.
            record.layout_changed = false;
            record.displaced.clear();
            record.displaced_sha256 = [0; 32];
        }
        if is_first {
            self.name(slot)?;
        } else if !self.is_named(other) {
            self.choose(other)?;
        }
        let offset = self.list.places.slots.get(usize::from(slot)).ok_or(Stuck::Profile)?.offset;
        // From here on nothing but the other firmware starts, until this one is whole.
        self.write(Part::Firmware(slot), offset, new.bytes.to_vec(), needs);
        self.hold(slot, offset, new.bytes, Standing::New)?;
        if let Some((_, record)) = &mut self.list.record {
            record.chosen = if is_first || self.unnamed.get(usize::from(other)) == Some(&true) { slot } else { other };
            *record.slots.get_mut(usize::from(slot)).ok_or(Stuck::Profile)? = new.is.clone();
        }
        self.note_alone()
    }

    /// Lets a slot start in the end. The menu app may have written the record since the table was there, so it is written
    /// alone. `renamed` writes it also where the slot starts already.
    pub(crate) fn finish(&mut self, slot: u8, renamed: bool) -> Result<(), Stuck> {
        let standing = self.whole(slot).ok_or(Stuck::NothingToStart(slot))?.standing;
        if self.is_named(slot) {
            return if renamed { self.note_alone() } else { Ok(()) };
        }
        self.name(slot)?;
        self.now = Some(Anchor { slot, standing });
        if let Some((_, record)) = &mut self.list.record {
            record.chosen = slot;
        }
        self.note_alone()
    }

    /// Marks both slots as read-only, unless they are. The last write: one that is cut there needs the backup.
    pub(crate) fn keep_apart(&mut self, profile: &Profile, flash: &[u8]) -> Result<(), Stuck> {
        self.apart = true;
        if let Some(write) = apart::write(profile, flash).ok_or(Stuck::Profile)? {
            self.list.writes.push(write);
            self.mark();
        }
        Ok(())
    }

    fn hold(&mut self, slot: u8, offset: u32, bytes: &[u8], standing: Standing) -> Result<(), Stuck> {
        let whole = Whole { piece: Piece { offset, bytes: bytes.to_vec() }, standing };
        *self.slots.get_mut(usize::from(slot)).ok_or(Stuck::Profile)? = Some(whole);
        if let (Standing::New, Some(unnamed)) = (standing, self.unnamed.get_mut(usize::from(slot))) {
            *unnamed = false;
        }
        // The slot that otadata names starts as soon as it is whole, and the first one where it names none.
        let named = self.list.otadata.slot().unwrap_or(0);
        if let Some(whole) = self.whole(named) {
            self.now = Some(Anchor { slot: named, standing: whole.standing });
        }
        Ok(())
    }
}

/// What a list for a reader without inkswitch begins from.
pub(crate) struct Sold<'a> {
    pub(crate) profile: &'a Profile,
    pub(crate) places: &'a Places,
    pub(crate) otadata: Otadata,
    pub(crate) built: &'a Built,
    /// The whole firmwares, each in its shipped place.
    pub(crate) firmwares: &'a [Firmware<'a>],
    /// What the menu calls the one in each slot afterwards, or until it goes.
    pub(crate) names: [String; 2],
    /// What is known of the one in each slot.
    pub(crate) standing: [Standing; 2],
    /// See [`Order::unnamed`].
    pub(crate) unnamed: [bool; 2],
    /// `None` if no slot holds a whole firmware. Then a new one comes.
    pub(crate) runs: Option<u8>,
    /// Whether the two that are there are one firmware in two versions, and nothing new comes. See [`apart::Pair`].
    pub(crate) is_one: bool,
}

/// Puts inkswitch beside what is there, and the new firmwares into their slots. The slot to start is left to the caller.
pub(crate) fn on_sold<'a>(sold: &Sold<'a>, new: [Option<New>; 2]) -> Result<Order<'a>, InstallRefusal> {
    let refused = || InstallRefusal::Profile;
    let Sold { profile, places, built, runs, .. } = *sold;
    let there = |slot: u8| sold.firmwares.iter().find(|f| f.from == slot);
    let [first_name, second_name] = &sold.names;
    let named = |name: &String, sha256| Identity { name: name.clone(), version: String::new(), sha256 };
    let slots = [0u8, 1].map(|slot| {
        let bytes = there(slot)?.bytes.to_vec();
        let offset = places.shipped.get(usize::from(slot))?.0;
        Some(Whole { piece: Piece { offset, bytes }, standing: *sold.standing.get(usize::from(slot))? })
    });
    let list = List { places, otadata: sold.otadata.clone(), record: None, writes: Vec::new() };
    let mut order = Order::new(list, slots, runs);
    order.unnamed = sold.unnamed;
    let stuck = |stuck| match stuck {
        Stuck::NothingElse(slot) => InstallRefusal::NothingElse(slot),
        Stuck::Profile | Stuck::NothingToStart(_) => InstallRefusal::Profile,
    };

    // The first slot begins at the same place in both tables. The menu app finds the versions by itself, with the rules in
    // profiles/firmwares.txt.
    let [new_first, new_second] = new;
    if runs.is_none() {
        order.name(u8::from(new_first.is_none())).map_err(stuck)?;
    }
    let begin = places.slots[0].offset;
    let mut later = None;
    let mut moves = there(1);
    let first = match (new_first, there(0)) {
        (Some(new), _) if runs != Some(0) => {
            let needs = order.whole(1).map(|w| w.piece.clone());
            order.write(Part::Firmware(0), begin, new.bytes.to_vec(), needs);
            order.hold(0, begin, new.bytes, Standing::New).map_err(stuck)?;
            new.is
        }
        (new, Some(kept)) => {
            later = new;
            named(first_name, kept.sha256)
        }
        (_, None) if runs.is_none() => Identity::default(),
        (_, None) => {
            let copied = moves.take().ok_or(InstallRefusal::NoFirmware)?;
            order.write(Part::Firmware(0), begin, copied.bytes.to_vec(), None);
            order.hold(0, begin, copied.bytes, Standing::Copied).map_err(stuck)?;
            named(first_name, copied.sha256)
        }
    };
    if let Some(standing) = order.whole(0).map(|w| w.standing) {
        if !order.is_named(0) {
            order.choose(0).map_err(stuck)?;
        }
        order.now = Some(Anchor { slot: 0, standing });
    }

    // The second slot's new place runs through the start of its old one. From here on only the first firmware starts.
    let standing = order.whole(1).map_or(Standing::New, |w| w.standing);
    let second = match (new_second, moves) {
        (Some(new), _) => Some((new.bytes, new.is, Standing::New)),
        (None, Some(moved)) => Some((moved.bytes, named(second_name, moved.sha256), standing)),
        (None, None) => None,
    };
    order.slots[1] = None;
    let mut identities = [first, Identity::default()];
    if let Some((bytes, is, standing)) = second {
        let needs = order.whole(0).map(|w| w.piece.clone());
        let offset = places.slots[1].offset;
        order.write(Part::Firmware(1), offset, bytes.to_vec(), needs);
        order.hold(1, offset, bytes, standing).map_err(stuck)?;
        identities[1] = is;
    }
    // Alone in the second slot it cannot start before our table is there, because the shipped one has that slot at another place.
    let waits = if order.whole(0).is_none() { order.now.take() } else { None };

    order.write(Part::Menu, places.menu.offset, list::menu(profile, built, places)?, None);
    // The first one also clears the other sector, which holds a piece of the shipped second slot.
    // The first one goes, and the record is not to name it meanwhile: the second is there already.
    let is_second = order.whole(0).is_none() || (later.is_some() && order.unnamed[0] && order.slots[1].is_some());
    let chosen = u8::from(is_second);
    order.list.record = Some((1, blank(chosen, identities)));
    order.note_alone().map_err(stuck)?;

    // In between, our loader meets the shipped table, which it starts like any other loader. The other way round, the
    // shipped loader would meet our table, and nobody saw that.
    order.write(Part::Loader, 0, list::loader(profile, built)?, None);
    // With one firmware the empty slot is there for its updates. With two, each would write its own over the other.
    // One that is there in two versions goes on updating itself. Whoever adds a version beside another wants to keep both.
    order.apart = later.is_some() || (order.slots.iter().all(Option::is_some) && !sold.is_one);
    let parts = if order.apart { apart::marked(&profile.installed) } else { profile.installed.clone() };
    let table = table::build(&parts).ok_or_else(refused)?;
    order.write(Part::Table, crate::check::TABLE_AT, table, None);
    order.now = order.now.or(waits);

    if let Some(new) = later {
        order.put(0, &new).map_err(stuck)?;
    }
    Ok(order)
}

/// A record before its first write.
pub(crate) fn blank(chosen: u8, slots: [Identity; 2]) -> Record {
    Record {
        sequence: 0,
        chosen,
        layout_changed: false,
        otadata_seen: [u32::MAX; 2],
        slots,
        displaced: String::new(),
        displaced_sha256: [0; 32],
    }
}
