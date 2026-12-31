//! A set-up that was cut off: finds out which one it was from the reader, the backup and the files, and plans the rest of it. It writes
//! nothing itself, and the page's memory of the first run counts for nothing.

use inkswitch_core::backup::{CheckedBackup, Description};
use inkswitch_core::begun::{begun, Begun};
use inkswitch_core::install::Built;
use inkswitch_core::lead::{Answer, Ask, Job, Look, Looked, State, Stopped, Why, Work};
use inkswitch_core::marks::Mark;
use inkswitch_core::picked::Picked;
use inkswitch_core::releases::Firmware;
use inkswitch_core::setup::{noted, plan, Data, Setup};
use inkswitch_core::shared::Shared;
use inkswitch_core::steps::Part;
use inkswitch_core::{inside, FlashRange, Inkswitch, Profile, Report};
use wasm_bindgen::prelude::wasm_bindgen;

use crate::asking::{Asking, Next};
use crate::check::FIRMWARES;
use crate::choices::{holdings, Choices};
use crate::overview::Overview;
use crate::plan::Plan;
use crate::sets::Given;

/// For each slot which of the files goes there. `None` keeps what the backup has.
type Way = [Option<usize>; 2];

/// What the page and the data of `profiles/` have for it.
pub(crate) struct Has {
    pub(crate) profile: Profile,
    pub(crate) built: Built,
    pub(crate) known: Vec<Firmware>,
    pub(crate) marks: Vec<Mark>,
    pub(crate) shared: Vec<Shared>,
    /// The flash of the reader, as its chip says, and the number of the chip.
    pub(crate) whole: FlashRange,
    pub(crate) chip: u32,
}

/// The name of a firmware, for the owner to look at or to give once more.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Naming {
    /// The name. Empty if there is none to suggest.
    pub name: String,
    /// Whether this set-up wrote it to the reader already. Then it stays.
    pub fixed: bool,
    /// What the firmware calls itself.
    pub says: Option<String>,
    /// Its version.
    pub version: Option<String>,
}

/// Looks at a reader that a set-up may have been cut off on.
#[wasm_bindgen]
pub struct Again {
    has: Has,
    description: (Description, String),
    backup: CheckedBackup,
    /// What the backup holds. The first run planned from the same.
    report: Report,
    before: Overview,
    files: Vec<Picked>,
    ways: Vec<(Way, Setup)>,
    asking: Asking,
    look: Look,
    held: Vec<u8>,
    /// What the reader holds, once it was read.
    flash: Vec<u8>,
    begun: Option<Begun>,
}

impl Again {
    /// `saved` is the flash and the description of the backup from before the set-up, and `files` are its new firmwares, in any order.
    pub(crate) fn new(has: Has, saved: (Vec<u8>, String), files: Vec<Picked>) -> Result<Self, String> {
        let (flash, text) = saved;
        let description = Description::parse(&text).map_err(|e| e.to_string())?;
        let backup = CheckedBackup::new(&description, flash).map_err(|e| e.to_string())?;
        let report = inside(std::slice::from_ref(&has.profile), &description.chip, backup.flash().to_vec());
        let before = Overview::inside(&has.profile, (&has.known, &has.marks), has.whole, backup.flash().to_vec())
            .ok_or("the page cannot read what is in it")?;
        let asking = Asking::new(has.chip).ok_or("nobody knows where this chip has its address")?;
        let (flash, look, held, ways) = (Vec::new(), Look::default(), Vec::new(), Vec::new());
        let description = (description, text);
        let mut again =
            Self { has, description, backup, report, before, files, ways, asking, look, held, flash, begun: None };
        let all: &[Way] = match again.files.len() {
            0 => &[[None, None]],
            1 => &[[Some(0), None], [None, Some(0)]],
            _ => &[[Some(0), Some(1)], [Some(1), Some(0)]],
        };
        let planned: Vec<Result<(Way, Setup), String>> =
            all.iter().map(|way| Ok((*way, again.setup(&again.choices(*way, None))?))).collect();
        let why = planned.iter().find_map(|one| one.as_ref().err()).cloned();
        again.ways = planned.into_iter().flatten().collect();
        if again.ways.is_empty() {
            return Err(why.unwrap_or_default());
        }
        Ok(again)
    }

    fn setup(&self, choices: &Choices) -> Result<Setup, String> {
        let data = Data { rules: FIRMWARES, known: &self.has.known };
        plan(&self.has.profile, &self.report, &self.backup, &self.has.built, choices.wish(), data)
            .map_err(|why| why.to_string())
    }

    fn files(&self, way: Way) -> Choices {
        Choices::of(way.map(|at| at.and_then(|at| self.files.get(at)).cloned()))
    }

    /// The names that the set-up wrote already, and for the rest what the firmwares suggest.
    fn names(&self, way: Way, noted: Option<&[Option<String>; 2]>) -> [(String, bool); 2] {
        let mut suggested = self.files(way).suggested_on(Some(&self.before)).into_iter();
        let mut names = [0, 1].map(|slot| {
            let own = suggested.next().unwrap_or_default();
            noted.and_then(|n| n[slot].clone()).map_or((own, false), |name| (name, true))
        });
        if names[0].0 == names[1].0 {
            names.iter_mut().filter(|(_, fixed)| !fixed).for_each(|(name, _)| name.clear());
        }
        names
    }

    /// With a name for each firmware, so that it can be planned. Up to the first record no write depends on them.
    fn choices(&self, way: Way, noted: Option<&[Option<String>; 2]>) -> Choices {
        let [first, second] = self.names(way, noted);
        let or = |(name, _): (String, bool), other: &str| if name.is_empty() { other.to_owned() } else { name };
        let (mut choices, there) = (self.files(way), holdings(Some(&self.before)));
        let is_empty = |slot: usize| way[slot].is_none() && there[slot].is_none();
        let first = if is_empty(0) { String::new() } else { or(first, "1") };
        let second = if is_empty(1) { String::new() } else { or(second, "2") };
        let _ = choices.call_on(Some(&self.before), &first, &second);
        choices
    }

    fn noted(&self, setup: &Setup) -> [Option<String>; 2] {
        noted(&self.has.profile, &self.backup, &setup.steps, &self.flash)
    }

    /// Holds what the reader has against each way.
    fn settle(&mut self) {
        let named =
            |(way, setup): &(Way, Setup)| Some((*way, self.setup(&self.choices(*way, Some(&self.noted(setup)))).ok()?));
        self.ways = self.ways.iter().filter_map(named).collect();
        let lists: Vec<_> = self.ways.iter().map(|(_, setup)| &setup.steps).collect();
        self.begun = Some(begun(&lists, &self.backup, &self.flash));
    }

    fn ask(&mut self, answer: Answer) {
        let Some((_, setup)) = self.ways.first() else { return };
        let job = Job { address: &self.description.0.mac, work: Work::List(&self.backup, &setup.steps) };
        let looked = self.look.next(&job, answer);
        let stopped = |why| Next::stopped(&Stopped { at: None, why, state: State::Untouched }, false);
        let (next, is_read) = match looked {
            Looked::Ask(ask) => {
                if let Ask::Compare { bytes, .. } = &ask {
                    self.held = bytes.to_vec();
                }
                (self.asking.put(&ask, ""), false)
            }
            Looked::Found(found) => {
                self.flash = found.flash;
                (Next::done(), true)
            }
            // The first way alone is what this look knows.
            Looked::No(Why::Neither) => {
                self.flash = std::mem::take(&mut self.look).read();
                (Next::done(), true)
            }
            Looked::No(why) => (stopped(why), false),
        };
        self.asking.asked = Some(Next { restarts: false, ..next });
        if is_read {
            self.held = Vec::new();
            self.settle();
        }
    }

    fn way(&self, way: usize) -> Result<&(Way, Setup), String> {
        self.ways.get(way).filter(|_| self.begun.is_some()).ok_or_else(|| "there is no such way".to_owned())
    }
}

#[wasm_bindgen]
impl Again {
    /// What comes next, as for [`crate::Work`]: `word`, `compare` or `read`, and at the end `done` or `stopped`. Never a write.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<Next> {
        if let Some(answer) = self.asking.answer.take() {
            self.ask(answer);
        }
        self.asking.asked.clone()
    }

    /// The bytes to compare with.
    #[must_use]
    pub fn bytes(&self) -> Vec<u8> {
        self.held.clone()
    }

    /// The answer to `word`, or nothing if the chip gave none.
    pub fn word(&mut self, bytes: Option<Vec<u8>>) {
        self.asking.word(bytes);
    }

    /// The answer to `compare`.
    pub fn holds(&mut self, same: bool) {
        self.asking.answer = Some(Answer::Holds(same));
    }

    /// The answer to `read`.
    pub fn read(&mut self, bytes: Vec<u8>) {
        self.asking.answer = Some(Answer::Bytes(bytes));
    }

    /// The answer to any of them if it did not work.
    pub fn failed(&mut self, why: &str) {
        self.asking.failed(why);
    }

    /// What the look showed. `nothing`: the reader is as the backup has it. `here`: a set-up with these files was cut off. `either`: the
    /// same, and the owner has to say which file goes into which slot. `neither`: it is none with these files. `None` before the end.
    #[must_use]
    pub fn found(&self) -> Option<String> {
        let found = match self.begun.as_ref()? {
            Begun::Nothing => "nothing",
            Begun::Here(_) => "here",
            Begun::Either(_) => "either",
            Begun::Neither => "neither",
        };
        Some(found.to_owned())
    }

    /// The ways that fit: one for `here`, two for `either`.
    #[must_use]
    pub fn fitting(&self) -> Vec<usize> {
        match &self.begun {
            Some(Begun::Here(way)) => vec![*way],
            Some(Begun::Either(ways)) => ways.clone(),
            _ => Vec::new(),
        }
    }

    /// Whether the loader or the menu app on the reader is neither that of the backup nor this page's. Then the set-up was begun with another
    /// version of the page, or it was cut right there.
    #[must_use]
    pub fn is_of_another_page(&self) -> bool {
        let Some((_, setup)) = self.ways.first().filter(|_| self.begun == Some(Begun::Neither)) else { return false };
        setup.steps.differs(&self.backup, &self.flash, |part| matches!(part, Part::Loader | Part::Menu))
    }

    /// What was in the slots before the set-up.
    #[must_use]
    pub fn before(&self) -> Overview {
        self.before.clone()
    }

    /// `absent` or `whole`: whether inkswitch was on it before.
    #[must_use]
    pub fn inkswitch(&self) -> String {
        if self.report.inkswitch == Some(Inkswitch::Whole) { "whole" } else { "absent" }.to_owned()
    }

    /// The firmware of each slot, as this way has them in the end.
    ///
    /// # Errors
    /// If there is no such way.
    pub fn named(&self, way: usize) -> Result<Vec<Naming>, String> {
        let (way, setup) = self.way(way)?;
        let there = holdings(Some(&self.before));
        let mut names = self.names(*way, Some(&self.noted(setup))).into_iter();
        Ok([0, 1]
            .map(|slot| {
                let (name, fixed) = names.next().unwrap_or_default();
                let file = way[slot].and_then(|at| self.files.get(at)).map(|file| file.called(FIRMWARES));
                let (says, version) =
                    file.or_else(|| there[slot].clone().map(|t| (t.name, t.version))).unwrap_or_default();
                Naming { name, fixed, says, version }
            })
            .to_vec())
    }

    /// The rest of the set-up with these names, for the owner to see before the yes.
    ///
    /// # Errors
    /// Says why it cannot go on like this.
    pub fn plan(&self, way: usize, first: &str, second: &str) -> Result<Plan, String> {
        let (way, setup) = self.way(way)?;
        // The record may have no write left, so another name would be shown and never written.
        let there = self.noted(setup);
        if there.iter().zip([first, second]).any(|(noted, name)| noted.as_deref().is_some_and(|noted| noted != name)) {
            return Err("the reader has another name for it already, from this set-up".to_owned());
        }
        let mut choices = self.files(*way);
        if let Some(why) = choices.call_on(Some(&self.before), first, second) {
            return Err(why);
        }
        let Has { profile, built, known, marks, shared, whole, chip } = &self.has;
        let built = Built { loader: built.loader.clone(), menu: built.menu.clone() };
        let given = Given { built, known, marks, shared, now: &self.before };
        let saved = (self.backup.flash().to_vec(), self.description.1.as_str());
        Plan::set_up(profile, &given, (&self.report, *whole, *chip), saved, &choices, Some(self.flash.clone()))
    }
}
