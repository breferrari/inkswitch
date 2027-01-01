//! Looks at a connected reader: gives the next question, and at the end what was found.

use inkswitch_core::install::Built;
use inkswitch_core::kept::Kept;
use inkswitch_core::left::left;
use inkswitch_core::marks::Mark;
use inkswitch_core::overview::{overview, Next};
use inkswitch_core::picked::{may_be_one, Picked, PickedRefusal};
use inkswitch_core::releases::Firmware;
use inkswitch_core::restore;
use inkswitch_core::{
    raw, Answers, FuseRegister, Inkswitch, Note, Operation, Profile, Refusal, Report, Revisions, Step,
};
use wasm_bindgen::prelude::wasm_bindgen;

use crate::backup::Backup;
use crate::choices::Choices;
use crate::data;
use crate::file::File;
use crate::lists::Lists;
use crate::overview::{Holding, Overview};
use crate::owner::Owner;
use crate::plan::{Plan, What};
use crate::sets::Given;

pub(crate) const FIRMWARES: &str = include_str!("../../../profiles/firmwares.txt");

/// What to ask the chip. None of it can write its flash.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    /// `security`: the ROM's 20 bytes of security information. `flash-id`: the three bytes that the flash chip answers.
    /// `word`: four bytes at this address. `flash`: a range of the flash.
    pub kind: String,
    /// The address, or where the range begins. 0 for the other two.
    pub offset: u32,
    /// How many bytes the answer has.
    pub length: u32,
    /// The slot, 0 or 1, whose firmware is asked for as a whole. That takes a while.
    pub slot: Option<u8>,
}

/// Of a later inkswitch the page changes nothing, a restore included.
const NEWER: &str = "newer";

/// The one stop that leaves the backup open: either the firmware or the choice of the model is wrong, and the owner may need it.
const OTHER_MODEL: &str = "other-model";

#[derive(Clone, Copy)]
enum Asked {
    Security,
    FlashId,
    /// A word that says which revision the chip has. It belongs to the answer of [`Operation::FlashId`].
    Revision(usize),
    Of(Operation),
}

/// Looks at one reader, for the model that the owner picked.
#[wasm_bindgen]
pub struct Check {
    profile: [Profile; 1],
    known: Vec<Firmware>,
    marks: Vec<Mark>,
    answers: Answers,
    asked: Option<Asked>,
    chip: Option<u32>,
    id: Option<u32>,
    words: Vec<u32>,
    report: Option<Report>,
    /// Whether to go on to what is in the slots.
    closer: bool,
    slot: Option<u8>,
    overview: Option<Overview>,
    /// Whether the slots were compared with the releases.
    is_compared: bool,
    /// The file in a slot that was released for another model.
    for_another: Option<String>,
}

#[wasm_bindgen]
impl Check {
    /// `brand` and `name` are those of a model that works.
    ///
    /// # Errors
    /// For any other model: there is nothing to compare its reader with.
    #[wasm_bindgen(constructor)]
    pub fn new(brand: &str, name: &str) -> Result<Check, String> {
        let profile = [data::profile(brand, name)?];
        let (answers, words) = (Answers::default(), Vec::new());
        Ok(Self {
            profile,
            known: data::firmwares()?,
            marks: data::marks()?,
            answers,
            asked: None,
            chip: None,
            id: None,
            words,
            report: None,
            closer: false,
            slot: None,
            overview: None,
            is_compared: false,
            for_another: None,
        })
    }

    /// The next question. `None` once all is known: then there is a [`Check::found`].
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<Question> {
        while self.asked.is_none() && self.report.is_none() {
            match inkswitch_core::check(&self.profile, &self.answers) {
                Step::Ask(Operation::SecurityInfo) => self.asked = Some(Asked::Security),
                Step::Ask(Operation::FlashId) => self.asked = Some(Asked::FlashId),
                Step::Ask(Operation::ReadFuse(register)) => match self.known(register) {
                    Some(word) => self.answers.fuse(register, Some(word)),
                    None => self.asked = Some(Asked::Of(Operation::ReadFuse(register))),
                },
                Step::Ask(operation) => self.asked = Some(Asked::Of(operation)),
                Step::Done(report) => self.report = Some(*report),
            }
        }
        if self.asked.is_none() && self.closer && self.overview.is_none() {
            match overview(&self.profile[0], &self.answers, FIRMWARES, &self.marks) {
                Next::Ask { operation, slot } => (self.asked, self.slot) = (Some(Asked::Of(operation)), slot),
                Next::Done(overview) => match left(&self.profile[0], &self.answers, &overview) {
                    Err(operation) => self.asked = Some(Asked::Of(operation)),
                    Ok(left) => {
                        let mut now = Overview::of(&overview, &self.profile[0].model, &self.known);
                        now.slots.iter_mut().zip(left).for_each(|(slot, is_left)| slot.is_left = is_left);
                        self.overview = Some(now);
                    }
                },
            }
        }
        self.asked.and_then(|asked| self.question(asked))
    }

    /// The answer to the last question, or nothing if the chip gave none. One of another length counts as none.
    pub fn answer(&mut self, bytes: Option<Vec<u8>>) {
        let Some(asked) = self.asked.take() else { return };
        self.slot = None;
        let word = |bytes: &[u8]| bytes.try_into().ok().map(u32::from_le_bytes);
        match asked {
            Asked::Security => {
                let security = bytes.as_deref().and_then(raw::security_info);
                self.chip = security.map(|s| s.chip_id);
                self.answers.security(security);
            }
            Asked::FlashId => {
                self.id = bytes.filter(|b| b.len() == 3).and_then(|b| word(&[b[0], b[1], b[2], 0]));
                self.revision_or_end(self.id.is_some());
            }
            Asked::Revision(_) => {
                let word = bytes.as_deref().and_then(word);
                self.words.extend(word);
                self.revision_or_end(word.is_some());
            }
            Asked::Of(Operation::ReadFuse(register)) => self.answers.fuse(register, bytes.as_deref().and_then(word)),
            Asked::Of(Operation::ReadFlash(range)) => self.answers.flash(range, bytes),
            Asked::Of(Operation::SecurityInfo | Operation::FlashId) => {}
        }
    }

    /// What was found. `None` while there is a question.
    #[must_use]
    pub fn found(&self) -> Option<Found> {
        let mut found = Found::of(self.report.as_ref()?);
        let marked = self.overview.iter().flat_map(|o| &o.slots).filter_map(|slot| slot.for_another.clone());
        let released = self.for_another.as_ref();
        let released =
            released.map(|file| format!("a slot holds the file {file}, which was released for another model"));
        // One reason is enough, and the mark says for which model.
        if let Some(why) = marked.chain(released).next() {
            found.against(why);
        }
        Some(found)
    }

    /// Compares what is in the slots with the releases. A firmware that was made for another model then stands against this reader, in
    /// [`Check::found`]. Lists that did not come say nothing. Without this call there is no
    /// [`Check::backup`].
    pub fn compare(&mut self, lists: &Lists) {
        self.is_compared = self.overview.is_some();
        let slots = self.overview.iter().flat_map(|overview| &overview.slots);
        self.for_another = slots.filter_map(|slot| slot.sha256.as_deref()).find_map(|sum| lists.for_another(sum));
    }

    /// Goes on to what is in the slots: there are questions again, and at the end an [`Check::overview`]. Nothing follows if
    /// something stands against this reader.
    pub fn look_closer(&mut self) {
        self.closer = self.found().is_some_and(|found| found.stop.is_none());
    }

    /// Begins a backup of this reader, once its slots were compared with the releases, nothing stands against it but a firmware for another
    /// model, and its revision is known. `tool` is what reads it and compares it with the chip, with its
    /// version, and `date` the day as `2027-01-31`.
    #[must_use]
    pub fn backup(&self, tool: &str, date: &str) -> Option<Backup> {
        let is_sound =
            self.is_compared && self.found().is_some_and(|found| found.stop.is_none_or(|stop| stop == OTHER_MODEL));
        let (report, chip) = (self.report.as_ref().filter(|_| is_sound)?, self.chip?);
        let revision = self.answers.revision()?.to_owned();
        Backup::of(report, chip, revision, self.profile[0].flash_bytes, tool, date)
    }

    /// Whether a backup could go back to this reader, also if its loader or its table is damaged.
    #[must_use]
    pub fn can_restore(&self) -> bool {
        self.report.as_ref().is_some_and(|report| {
            let is_later = Found::of(report).stop.is_some_and(|stop| stop == NEWER);
            !is_later && restore::may_be_written(report) && self.answers.whole_flash().is_some() && self.chip.is_some()
        })
    }

    /// Asks whose the connected reader is, to tell its backups from those of another one. `None` before the chip gave its number.
    #[must_use]
    pub fn owner(&self) -> Option<Owner> {
        Owner::of(self.chip?)
    }

    /// What a backup, given as its two files, would bring to this reader.
    ///
    /// # Errors
    /// Says why it cannot go there.
    pub fn restore(&self, flash: Vec<u8>, description: &str) -> Result<Plan, String> {
        let (Some(report), Some(chip), true) = (&self.report, self.chip, self.can_restore()) else {
            return Err("this reader cannot take a backup from the page".to_owned());
        };
        Plan::restore(
            &self.profile[0],
            (&self.known, &self.marks),
            (report, self.answers.whole_flash(), chip),
            flash,
            description,
        )
    }

    /// Whether both slots have the read-only mark after a set-up that leaves a firmware in each, with these files for them. One firmware in two
    /// versions does not get it while nothing new comes, and a file that its slot holds already is not new.
    #[must_use]
    pub fn marks_slots(&self, first: Option<File>, second: Option<File>) -> bool {
        let Some(now) = &self.overview else { return false };
        let is_new = |(file, slot): (&Option<File>, &Holding)| {
            let picked = file.as_ref().and_then(|file| file.picked.as_ref());
            picked.is_some_and(|picked| slot.sha256.as_deref() != Some(&picked.firmware.sum()))
        };
        let is_marked = self.report.as_ref().is_some_and(|report| report.apart == Some(true));
        is_marked || !now.is_one || [first, second].iter().zip(&now.slots).any(is_new)
    }

    /// Whether the slots of a backup, given as its flash, hold what [`Check::overview`] says. The owner said yes to that.
    #[must_use]
    pub fn is_as_seen(&self, flash: Vec<u8>) -> bool {
        let (Some(whole), Some(seen)) = (self.answers.whole_flash(), &self.overview) else { return false };
        let inside = Overview::inside(&self.profile[0], (&self.known, &self.marks), whole, flash);
        let plain = |from: &Overview| {
            let mut from = from.clone();
            // Only the look at the reader itself asks for that.
            from.slots.iter_mut().for_each(|slot| slot.is_left = false);
            from
        };
        inside.is_some_and(|inside| plain(&inside) == plain(seen))
    }

    /// What a set-up would leave on this reader. `flash` and `description` are the backup that was just made of it, `loader` and
    /// `menu` are inkswitch's own two images. The names in `choices` are those that the owner saw.
    ///
    /// # Errors
    /// Says why it cannot be set up so.
    pub fn set_up(
        &self,
        flash: Vec<u8>,
        description: &str,
        loader: Vec<u8>,
        menu: Vec<u8>,
        choices: &Choices,
    ) -> Result<Plan, String> {
        let is_sound = self.is_compared && self.found().is_some_and(|found| found.stop.is_none());
        let reader = (self.report.as_ref().filter(|_| is_sound), self.answers.whole_flash(), self.chip);
        let ((Some(report), Some(whole), Some(chip)), Some(now)) = (reader, &self.overview) else {
            return Err("this reader cannot be set up from the page".to_owned());
        };
        let shared = data::shared(&self.known)?;
        let built = Built { loader, menu };
        let given = Given { built, known: &self.known, marks: &self.marks, shared: &shared, now };
        Plan::set_up(&self.profile[0], &given, (report, whole, chip), (flash, description), choices)
    }

    /// Goes on with a set-up that was cut off. `list` is what [`Plan::list`] gave before its first write, and `owner` has heard whose this reader
    /// is. Nothing is planned again. The work looks at the reader first, for where to go on. `None` if the list is of
    /// another reader, damaged, or of another format, or if this reader can take no write.
    #[must_use]
    pub fn go_on(&self, list: &[u8], owner: &Owner) -> Option<Plan> {
        let (Some(whole), Some(chip), true) = (self.answers.whole_flash(), self.chip, self.can_restore()) else {
            return None;
        };
        let kept = Kept::parse(list)?;
        let fits = owner.address()? == kept.address && kept.before.length() == whole.length() as usize;
        fits.then(|| Plan { address: kept.address.clone(), chip, what: What::GoOn(Box::new(kept)) })
    }

    /// Looks at a file that the owner gives for this reader.
    #[must_use]
    pub fn file(&self, bytes: &[u8]) -> File {
        let picked = Picked::new(&self.profile[0], Revisions::of(&self.answers), &self.known, &self.marks, bytes);
        File::of(picked, &self.known, &self.profile[0].model)
    }

    /// The same for one that is too long to be read at all. `None` if it is not.
    #[must_use]
    pub fn too_long(&self, bytes: f64) -> Option<File> {
        // A length is a whole number and far below what a float holds.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let is_short = may_be_one(&self.profile[0], bytes as u64);
        (!is_short).then(|| File::of(Err(PickedRefusal::TooLong), &self.known, &self.profile[0].model))
    }

    /// What is in the slots. `None` while there is a question.
    #[must_use]
    pub fn overview(&self) -> Option<Overview> {
        self.overview.clone()
    }
}

impl Check {
    fn revision_words(&self) -> Option<[FuseRegister; 3]> {
        raw::revision_words(self.chip?)
    }

    /// A word that came with the chip's revision.
    fn known(&self, register: FuseRegister) -> Option<u32> {
        let at = self.revision_words()?.iter().position(|word| *word == register)?;
        self.words.get(at).copied()
    }

    /// The flash's id goes to the rules together with the chip's revision, as esptool gives the two.
    fn revision_or_end(&mut self, sound: bool) {
        let Some(id) = self.id.filter(|_| sound) else { return self.answers.flash_id(None) };
        match (<[u32; 3]>::try_from(self.words.as_slice()), self.revision_words()) {
            (Ok(words), _) => self.answers.flash_id(Some(raw::flash_id(id, words))),
            (Err(_), Some(_)) => self.asked = Some(Asked::Revision(self.words.len())),
            // Nobody knows where this chip has its revision. The rules refuse it for that, and not because it was silent.
            (Err(_), None) => self.answers.flash_id(Some(raw::flash_id(id, [0; 3]))),
        }
    }

    fn question(&self, asked: Asked) -> Option<Question> {
        let of = |kind: &str, offset, length| Some(Question { kind: kind.to_owned(), offset, length, slot: self.slot });
        match asked {
            Asked::Security => of("security", 0, 20),
            Asked::FlashId => of("flash-id", 0, 3),
            Asked::Revision(i) => of("word", self.revision_words()?.get(i)?.address(), 4),
            Asked::Of(Operation::ReadFuse(register)) => of("word", register.address(), 4),
            Asked::Of(Operation::ReadFlash(range)) => of("flash", range.offset(), range.length()),
            Asked::Of(Operation::SecurityInfo | Operation::FlashId) => None,
        }
    }
}

/// What is on the reader, and whether the page may go on with it.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// Nothing if the page may go on. Else what stands against it: `no-answer`, `locked`, `lock-unread`, `newer`, `other-reader`,
    /// `unread`, `damaged`, which is the table, or `other-model`.
    pub stop: Option<String>,
    /// Each reason, in the words of the rules.
    pub reasons: Vec<String>,
    /// What the owner should know, and what stops nothing.
    pub notes: Vec<String>,
    /// `absent`, `whole` or `partial`, once that can be told.
    pub inkswitch: Option<String>,
}

impl Found {
    /// With a firmware of another model in a slot. What stood against the reader before comes first.
    fn against(&mut self, why: String) {
        self.stop.get_or_insert_with(|| OTHER_MODEL.to_owned());
        self.reasons.push(why);
    }

    fn of(report: &Report) -> Self {
        let later = report.notes.contains(&Note::RecordLater);
        let first = [
            ("no-answer", report.refusals.contains(&Refusal::NoAnswer)),
            ("locked", report.refusals.iter().any(|r| matches!(r, Refusal::Locked(_)))),
            ("lock-unread", report.refusals.iter().any(is_unread_lock)),
            (NEWER, later || report.refusals.contains(&Refusal::OtherInkswitch)),
            ("other-reader", report.refusals.iter().any(is_another)),
            ("unread", report.refusals.iter().any(|r| !r.is_of_the_table())),
            ("damaged", !report.refusals.is_empty()),
        ];
        let (against, notes): (Vec<&Note>, Vec<&Note>) = report.notes.iter().partition(|n| **n == Note::RecordLater);
        Self {
            stop: first.iter().find(|(_, is)| *is).map(|(name, _)| (*name).to_owned()),
            reasons: report
                .refusals
                .iter()
                .map(ToString::to_string)
                .chain(against.iter().map(ToString::to_string))
                .collect(),
            notes: notes.iter().map(ToString::to_string).collect(),
            inkswitch: report.inkswitch.as_ref().map(|i| {
                match i {
                    Inkswitch::Absent => "absent",
                    Inkswitch::Whole => "whole",
                    Inkswitch::Partial(_) => "partial",
                }
                .to_owned()
            }),
        }
    }
}

/// A lock that is closed, or one that cannot be ruled out.
fn is_unread_lock(refusal: &Refusal) -> bool {
    matches!(refusal, Refusal::SecurityUnreadable | Refusal::FuseUnreadable(_))
}

fn is_another(refusal: &Refusal) -> bool {
    matches!(refusal, Refusal::UnknownChip(_) | Refusal::UnknownFlash(..) | Refusal::UnknownTable)
}
