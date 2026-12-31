//! What a set-up changes, for the list that the owner says yes to.

use inkswitch_core::apart::{Keeps, Pair};
use inkswitch_core::backup::{CheckedBackup, Description};
use inkswitch_core::install::Built;
use inkswitch_core::lead::Found;
use inkswitch_core::marks::Mark;
use inkswitch_core::releases::{Firmware, Place};
use inkswitch_core::setup::{fits, plan, Anchor, Data, Setup, Standing};
use inkswitch_core::shared::{self, From, Shared};
use inkswitch_core::steps::Part;
use inkswitch_core::tried::{How, Tried};
use inkswitch_core::{FlashRange, Profile, Report};
use wasm_bindgen::prelude::wasm_bindgen;

use crate::check::FIRMWARES;
use crate::choices::Choices;
use crate::overview::Overview;
use crate::plan::{Plan, What};

/// The reader as it will be, and what is known of that.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sets {
    /// The slots and all other parts, as they will be.
    pub overview: Overview,
    /// The firmware of each slot. One without a name is no firmware: the slot is empty.
    pub after: Vec<After>,
    /// The slot, 0 or 1, that the menu begins on.
    pub start: u8,
    /// What goes, and is then only in the backup. Empty for one that does not say its name.
    pub goes: Vec<String>,
    /// The slots, 0 or 1, with something that is not whole. It may be written over.
    pub damaged: Vec<u8>,
    /// Whether inkswitch comes with it: its loader, its table and its menu app.
    pub comes: bool,
    /// Whether the partition table is written.
    pub table: bool,
    /// Whether both slots are marked as read-only afterwards.
    pub apart: bool,
    /// Of two that stay: `one` if they are one firmware in two versions, `unsaid` if that cannot be told.
    pub pair: Option<String>,
    /// What is known of the settings that the two share. `None` if nobody looked.
    pub shared: Option<Sharing>,
    /// What starts if it is cut off, in the order of the writes.
    pub cuts: Vec<Cut>,
}

/// A firmware as it will be in its slot.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct After {
    /// Its name in the menu.
    pub name: Option<String>,
    /// `new`, `stays`, or `moves` from the other slot.
    pub comes: String,
    /// `reader` or `emulator`: this very file was seen to work there. `version-reader` or `version-emulator`: another file of this
    /// version was. `newer` than what was seen, `never` seen, or `unknown` if it does not say what it is.
    pub tried: String,
    /// The version that it says.
    pub version: Option<String>,
    /// A later version that was seen, or that is on the reader now.
    pub older_than: Option<String>,
    /// What its own update does. `None` is not known.
    pub update: Option<String>,
    /// Whether it leaves a slot alone that is marked as read-only: `yes`, `no` or `unknown`.
    pub keeps: String,
    /// Whether it carries a hash of itself.
    pub has_hash: bool,
}

/// What two firmwares do to each other's settings.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sharing {
    /// In the reader's flash.
    pub flash: String,
    /// How that was found: on a `reader`, in the `emulator`, or in the `source`.
    pub flash_from: String,
    /// On the card.
    pub card: String,
    /// The same for the card.
    pub card_from: String,
}

/// What a cut in some of the writes leaves.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cut {
    /// The first of these writes, from 1 on.
    pub from: u32,
    /// The last one.
    pub to: u32,
    /// The slot, 0 or 1, of the firmware that starts then.
    pub slot: u8,
    /// Its name, if it says one.
    pub name: Option<String>,
    /// `runs`: the one that starts now. `before`: it started before that one. `unnamed`: nothing says that it ever ran here. `copied`:
    /// the one that starts now, in its new place. `new`: it comes with this and never started here.
    pub standing: String,
    /// Whether nothing starts, because the loader or the table is written.
    pub nothing: bool,
    /// Whether this firmware was tried with inkswitch and not seen to work.
    pub doubtful: bool,
}

/// What the page has for a set-up: the loader and the menu app, and the data of `profiles/`.
pub(crate) struct Given<'a> {
    pub(crate) built: Built,
    pub(crate) known: &'a [Firmware],
    pub(crate) marks: &'a [Mark],
    pub(crate) shared: &'a [Shared],
    /// What is on the reader now.
    pub(crate) now: &'a Overview,
}

impl Plan {
    /// `whole` is the flash of the reader, as its chip says, and `chip` its number. `there` is what a look read on a reader that a set-up
    /// was cut off on, and then `report` is that of the backup.
    pub(crate) fn set_up(
        profile: &Profile,
        given: &Given,
        reader: (&Report, FlashRange, u32),
        saved: (Vec<u8>, &str),
        choices: &Choices,
        there: Option<Vec<u8>>,
    ) -> Result<Self, String> {
        let ((report, whole, chip), (flash, description)) = (reader, saved);
        let description = Description::parse(description).map_err(|e| e.to_string())?;
        fits(report, false).map_err(|e| e.to_string())?;
        let backup = CheckedBackup::new(&description, flash.clone()).map_err(|e| e.to_string())?;
        let data = Data { rules: FIRMWARES, known: given.known };
        let setup = plan(profile, report, &backup, &given.built, choices.wish(), data).map_err(|e| e.to_string())?;

        let found = match there {
            None => None,
            Some(flash) => {
                let begin = setup.steps.done(&backup, &flash);
                Some(Found { begin: begin.ok_or("the names are not those that this set-up was begun with")?, flash })
            }
        };
        let mut after = flash;
        setup.steps.apply(&mut after);
        let overview = Overview::inside(profile, (given.known, given.marks), whole, after)
            .ok_or("the list leaves a reader that the page cannot read")?;
        let told = Sets::of(&setup, given, choices, overview);
        let (backup, setup, told) = (Box::new(backup), Box::new(setup), Box::new(told));
        Ok(Self { description, chip, what: What::SetUp { backup, setup, told, found } })
    }
}

impl Sets {
    fn of(setup: &Setup, given: &Given, choices: &Choices, overview: Overview) -> Self {
        let after = [0usize, 1].map(|slot| {
            let Some(is) = &setup.after[slot] else { return After::default() };
            let tried = &is.tried;
            let has_hash = choices.released()[slot].is_none_or(inkswitch_core::add::Released::has_hash);
            After {
                name: Some(is.name.clone()),
                comes: match is.standing {
                    Standing::New => "new",
                    Standing::Copied => "moves",
                    _ => "stays",
                }
                .to_owned(),
                tried: how(tried.how).to_owned(),
                version: tried.version.clone(),
                older_than: tried.older_than.clone(),
                update: tried.update.clone(),
                keeps: match is.keeps {
                    Keeps::Yes => "yes",
                    Keeps::No => "no",
                    Keeps::Unknown => "unknown",
                }
                .to_owned(),
                has_hash,
            }
        });
        let shared = match &setup.after {
            [Some(first), Some(second)] => says(&first.tried)
                .zip(says(&second.tried))
                .and_then(|(first, second)| shared::of(given.shared, [first, second]))
                .map(Sharing::of),
            _ => None,
        };
        Self {
            overview,
            cuts: cuts(setup, &after, given.now),
            after: after.to_vec(),
            start: setup.start,
            goes: setup.goes.iter().map(|name| name.clone().unwrap_or_default()).collect(),
            damaged: setup.broken.clone(),
            comes: setup.originals.is_some(),
            table: setup.steps.parts().any(|part| part == Part::Table),
            apart: setup.apart,
            pair: match setup.pair {
                Some(Pair::One(_)) => Some("one".to_owned()),
                Some(Pair::Unsaid) => Some("unsaid".to_owned()),
                Some(Pair::Two) | None => None,
            },
            shared,
        }
    }
}

fn says(tried: &Tried) -> Option<(&str, &str)> {
    tried.firmware.as_deref().zip(tried.version.as_deref())
}

fn how(how: How) -> &'static str {
    match how {
        How::ThisFile(Place::Reader) => "reader",
        How::ThisFile(Place::Emulator) => "emulator",
        How::ThisVersion(Place::Reader) => "version-reader",
        How::ThisVersion(Place::Emulator) => "version-emulator",
        How::Newer => "newer",
        How::Never => "never",
        How::CannotTell => "unknown",
    }
}

impl Sharing {
    fn of(from: &Shared) -> Self {
        let how = |from: From| match from {
            From::Reader => "reader",
            From::Emulator => "emulator",
            From::Source => "source",
        };
        Self {
            flash: from.flash.text.clone(),
            flash_from: how(from.flash.from).to_owned(),
            card: from.card.text.clone(),
            card_from: how(from.card.from).to_owned(),
        }
    }
}

/// One for each run of writes after which the same thing starts.
fn cuts(setup: &Setup, after: &[After; 2], now: &Overview) -> Vec<Cut> {
    let mut cuts: Vec<Cut> = Vec::new();
    for (i, (part, anchor)) in setup.steps.parts().zip(&setup.anchors).enumerate() {
        let Anchor { slot, standing } = *anchor;
        let runs = || now.slots.iter().find(|slot| slot.starts);
        let name = match standing {
            Standing::New => after.get(usize::from(slot)).and_then(|a| a.name.clone()),
            Standing::Copied => runs().and_then(|s| s.name.clone()),
            _ => now.slots.get(usize::from(slot)).and_then(|s| s.name.clone()),
        };
        let number = u32::try_from(i + 1).unwrap_or(u32::MAX);
        let cut = Cut {
            from: number,
            to: number,
            slot,
            name,
            standing: match standing {
                Standing::Runs => "runs",
                Standing::Before => "before",
                Standing::Unnamed => "unnamed",
                Standing::Copied => "copied",
                Standing::New => "new",
            }
            .to_owned(),
            nothing: matches!(part, Part::Loader | Part::Table),
            doubtful: setup.doubtful.contains(&i),
        };
        match cuts.last_mut() {
            Some(last) if Cut { from: last.from, to: last.to, ..cut.clone() } == *last => last.to = number,
            _ => cuts.push(cut),
        }
    }
    cuts
}
