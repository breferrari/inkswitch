//! What is in the slots and below them, as the page shows it.

use inkswitch_core::apart::{Keeps, Pair};
use inkswitch_core::marks::Mark;
use inkswitch_core::overview::{self, overview, Holds, Next, Purpose, Update};
use inkswitch_core::picked::for_another;
use inkswitch_core::releases::Firmware;
use inkswitch_core::setup::{self, SetupRefusal};
use inkswitch_core::{Answers, FlashRange, Profile};
use wasm_bindgen::prelude::wasm_bindgen;

use crate::check::FIRMWARES;

/// What is on a reader.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Overview {
    /// The slots, in the order of the table.
    pub slots: Vec<Holding>,
    /// All parts of the flash, in the same order, the slots too.
    pub places: Vec<Place>,
    /// Why no other firmware can be put on this reader now, if there is a reason in its slots.
    pub against: Option<String>,
    /// Whether two slots hold one firmware, in whatever versions.
    pub(crate) is_one: bool,
}

/// What is in one slot.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Holding {
    /// `nothing`, `whole`, `damaged` or `unread`.
    pub holds: String,
    /// Whether something is left in a slot that holds `nothing`, as after a write that was cut off. Only [`crate::Check`] looks for it.
    pub is_left: bool,
    /// What the firmware is called, if it says so. Somebody else wrote it.
    pub name: Option<String>,
    /// Its version, in the same way.
    pub version: Option<String>,
    /// What there is to say of an update in it.
    pub update: Option<String>,
    /// Whether that update is on trial, so that a restart may undo it.
    pub on_trial: bool,
    /// Whether it starts, or stands first in the boot menu.
    pub starts: bool,
    /// The SHA-256 of a whole firmware. It stays in the page.
    pub sha256: Option<Vec<u8>>,
    /// Why it cannot be kept, if it cannot.
    pub cannot_stay: Option<String>,
    /// The kind of that: `menu` if it was not seen to work with the boot menu, and `start` if no loader starts it.
    pub against_staying: Option<String>,
    /// That it was built for another model, if a mark in it says so.
    pub for_another: Option<String>,
    /// Whether the firmware may write over a slot with the read-only mark.
    pub ignores_mark: bool,
}

/// A part of the flash.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    /// Its name in the table.
    pub label: String,
    /// Where it begins.
    pub offset: u32,
    /// How long it is.
    pub size: u32,
    /// `settings`, `choice`, `slot`, `menu`, `record`, `files`, `crash` or `other`.
    pub purpose: String,
}

impl Overview {
    /// What is in these bytes of a whole flash. `None` if the table in it is not one of the profile's.
    pub(crate) fn inside(
        profile: &Profile,
        (known, marks): (&[Firmware], &[Mark]),
        whole: FlashRange,
        flash: Vec<u8>,
    ) -> Option<Self> {
        let mut answers = Answers::default();
        answers.flash(whole, Some(flash));
        match overview(profile, &answers, FIRMWARES, marks) {
            Next::Done(all) => Some(Self::of(&all, &profile.model, known)),
            Next::Ask { .. } => None,
        }
    }

    /// `model` is brand and name.
    pub(crate) fn of(from: &overview::Overview, model: &str, known: &[Firmware]) -> Self {
        let slots = (0..).zip(&from.slots).map(|(number, slot)| Holding::of(number, slot, model, known));
        let against = setup::against(from).map(|why| why.to_string());
        let is_one = matches!(from.pair, Some(Pair::One(_)));
        Self { slots: slots.collect(), places: from.places.iter().map(Place::of).collect(), against, is_one }
    }
}

impl Holding {
    fn of(number: u8, from: &overview::Slot, model: &str, known: &[Firmware]) -> Self {
        let holds = match from.holds {
            Holds::Nothing => "nothing",
            Holds::Whole => "whole",
            Holds::Damaged => "damaged",
            Holds::Unread => "unread",
        };
        let against = setup::against_keeping(from, number, model, known);
        let kind =
            against
                .as_ref()
                .map(|why| if matches!(why, SetupRefusal::NotSeenToWork { .. }) { "menu" } else { "start" });
        let called = known.iter().flat_map(|f| &f.not_seen_to_work).filter(|n| n.model == model);
        let mut called = called.filter(|n| n.app_name.is_some() && n.app_name == from.name);
        Self {
            holds: holds.to_owned(),
            is_left: false,
            name: called.find_map(|n| n.called.clone()).or_else(|| from.name.clone()),
            version: from.version.clone(),
            update: from.update.map(|update| update.says(number)),
            on_trial: from.update == Some(Update::OnTrial),
            starts: from.starts,
            sha256: from.sha256.map(Vec::from),
            cannot_stay: against.map(|why| why.to_string()),
            against_staying: kind.map(str::to_owned),
            for_another: from.for_another.as_ref().map(|mark| {
                for_another(
                    &format!("the firmware in the {} slot", if number == 0 { "first" } else { "second" }),
                    mark,
                    model,
                )
            }),
            ignores_mark: from.keeps.is_some_and(|keeps| keeps != Keeps::Yes),
        }
    }
}

impl Place {
    fn of(from: &overview::Place) -> Self {
        let purpose = match from.purpose {
            Purpose::Settings => "settings",
            Purpose::Choice => "choice",
            Purpose::Slot => "slot",
            Purpose::Menu => "menu",
            Purpose::Record => "record",
            Purpose::Files => "files",
            Purpose::Crash => "crash",
            Purpose::Other => "other",
        };
        Self { label: from.label.clone(), offset: from.offset, size: from.size, purpose: purpose.to_owned() }
    }
}
