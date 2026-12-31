//! What the owner wants in the slots, with the names for the menu.

use inkswitch_core::add::{check_name, Released};
use inkswitch_core::picked::Picked;
use inkswitch_core::setup::{called, Called, Choice, SetupRefusal, Wish};
use wasm_bindgen::prelude::wasm_bindgen;

use crate::check::{Check, FIRMWARES};
use crate::file::File;
use crate::overview::Holding;

/// For each slot a file, or what is there. The names are asked for once the files are known.
#[wasm_bindgen]
pub struct Choices {
    files: [Option<Picked>; 2],
    names: [String; 2],
}

#[wasm_bindgen]
impl Choices {
    /// Without a file the slot keeps what it has. One that was refused counts as none.
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(first: Option<File>, second: Option<File>) -> Self {
        let files = [first, second].map(|file| file.and_then(|file| file.picked));
        Self { files, names: [String::new(), String::new()] }
    }

    /// A name for each slot that the owner can change. Empty where the firmware does not say one, or where there is none.
    #[must_use]
    pub fn suggested(&self, check: &Check) -> Vec<String> {
        let slots = holdings(check);
        let says = self.files.each_ref().map(|file| file.as_ref().map(|f| f.called(FIRMWARES)));
        let two = [0, 1].map(|slot| {
            let there = slots[slot].as_ref();
            let (name, version, stays) = match &says[slot] {
                Some((name, version)) => (name, version, false),
                None => there.map(|there| (&there.name, &there.version, true))?,
            };
            Some(Called { name: name.as_deref(), version: version.as_deref(), stays })
        });
        called(two).map(Option::unwrap_or_default).to_vec()
    }

    /// Takes the names of the owner. Gives why they do not go, or nothing.
    pub fn call(&mut self, check: &Check, first: &str, second: &str) -> Option<String> {
        self.names = [first.to_owned(), second.to_owned()];
        let slots = holdings(check);
        let holds = [0, 1].map(|slot| self.files[slot].is_some() || slots[slot].is_some());
        let wrong = holds.iter().zip(&self.names).filter(|(holds, _)| **holds).find_map(|(_, n)| check_name(n).err());
        let same = holds == [true, true] && first == second;
        wrong.map(|why| why.to_string()).or_else(|| same.then(|| SetupRefusal::SameName.to_string()))
    }
}

/// A name for each box before there is a file: `new` has what the page calls the firmware that comes, or nothing where the slot keeps its own, and `versions` its version, or nothing.
/// Two with the same name get what tells them apart. Empty where there is nothing, or where what is there says no name.
#[wasm_bindgen]
#[must_use]
pub fn names(check: &Check, new: Vec<String>, versions: Vec<String>) -> Vec<String> {
    let slots = holdings(check);
    let some = |all: &[String], slot: usize| all.get(slot).filter(|text| !text.is_empty()).cloned();
    let says = [0, 1].map(|slot| match some(&new, slot) {
        Some(name) => Some((Some(name), some(&versions, slot), false)),
        None => slots[slot].as_ref().map(|there| (there.name.clone(), there.version.clone(), true)),
    });
    let two = says.each_ref().map(|one| {
        one.as_ref().map(|(name, version, stays)| Called {
            name: name.as_deref(),
            version: version.as_deref(),
            stays: *stays,
        })
    });
    called(two).map(Option::unwrap_or_default).to_vec()
}

/// What stands against these two names, of which one may be empty where no firmware is: `same`, `long`, or the first sign that the menu cannot show. A
/// space at an end is no fault: the page takes it away.
#[wasm_bindgen]
#[must_use]
pub fn name_fault(first: &str, second: &str) -> Option<String> {
    let sign = |name: &str| name.chars().find(|c| !(' '..='~').contains(c)).map(String::from);
    let one = |name: &str| {
        if name.is_empty() || check_name(name).is_ok() {
            None
        } else {
            sign(name).or(Some("long".to_owned()))
        }
    };
    one(first).or_else(|| one(second)).or_else(|| (!first.is_empty() && first == second).then(|| "same".to_owned()))
}

impl Choices {
    pub(crate) fn released(&self) -> [Option<&Released>; 2] {
        self.files.each_ref().map(|file| file.as_ref().map(|f| &f.firmware))
    }

    /// With two new ones the first slot starts, because the rules want one named. Else they take one that stays.
    pub(crate) fn wish(&self) -> Wish<'_> {
        let [first, second] = self.released();
        let choice = |file, name| match file {
            Some(released) => Choice::New(released, name),
            None => Choice::Keep(Some(name).filter(|name| !name.is_empty())),
        };
        let start = (first.is_some() && second.is_some()).then_some(0);
        Wish { choices: [choice(first, self.names[0].as_str()), choice(second, self.names[1].as_str())], start }
    }
}

/// What is whole in each slot now.
fn holdings(check: &Check) -> [Option<Holding>; 2] {
    let mut slots = check.overview().map(|o| o.slots).unwrap_or_default().into_iter();
    [slots.next(), slots.next()].map(|slot| slot.filter(|slot| slot.holds == "whole"))
}
