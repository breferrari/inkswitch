//! What the owner wants in the slots, with the names for the menu.

use inkswitch_core::add::{check_name, Released};
use inkswitch_core::picked::Picked;
use inkswitch_core::setup::{called, Called, Choice, SetupRefusal, Wish};
use wasm_bindgen::prelude::wasm_bindgen;

use crate::check::{Check, FIRMWARES};
use crate::file::File;
use crate::overview::{Holding, Overview};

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
        Self::of([first, second].map(|file| file.and_then(|file| file.picked)))
    }

    /// A name for each slot that the owner can change. Empty where the firmware does not say one, or where there is none.
    #[must_use]
    pub fn suggested(&self, check: &Check) -> Vec<String> {
        self.suggested_on(check.overview().as_ref())
    }

    /// Takes the names of the owner. Gives why they do not go, or nothing.
    pub fn call(&mut self, check: &Check, first: &str, second: &str) -> Option<String> {
        self.call_on(check.overview().as_ref(), first, second)
    }
}

#[cfg_attr(not(feature = "untried"), allow(dead_code))]
impl Choices {
    pub(crate) fn of(files: [Option<Picked>; 2]) -> Self {
        Self { files, names: [String::new(), String::new()] }
    }

    /// The same as [`Choices::suggested`], for a reader of which this is known.
    pub(crate) fn suggested_on(&self, overview: Option<&Overview>) -> Vec<String> {
        let slots = holdings(overview);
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

    /// The same as [`Choices::call`], for a reader of which this is known.
    pub(crate) fn call_on(&mut self, overview: Option<&Overview>, first: &str, second: &str) -> Option<String> {
        self.names = [first.to_owned(), second.to_owned()];
        let slots = holdings(overview);
        let holds = [0, 1].map(|slot| self.files[slot].is_some() || slots[slot].is_some());
        let wrong = holds.iter().zip(&self.names).filter(|(holds, _)| **holds).find_map(|(_, n)| check_name(n).err());
        let same = holds == [true, true] && first == second;
        wrong.map(|why| why.to_string()).or_else(|| same.then(|| SetupRefusal::SameName.to_string()))
    }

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
pub(crate) fn holdings(overview: Option<&Overview>) -> [Option<Holding>; 2] {
    let mut slots = overview.map(|o| o.slots.clone()).unwrap_or_default().into_iter();
    [slots.next(), slots.next()].map(|slot| slot.filter(|slot| slot.holds == "whole"))
}
