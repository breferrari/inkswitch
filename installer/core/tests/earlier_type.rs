//! A reader that has the small partition with the type from before. Each command works on it, and none changes that type. With
//! two firmwares the table gets the mark on both slots, as the last write, and nothing else in it changes.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use inkswitch_core::add::Released;
use inkswitch_core::setup::{Choice, Data, Wish};
use inkswitch_core::steps::{Part, Steps, Write};
use inkswitch_core::{add, inside, remove, setup, table, update, Inkswitch, Layout, Report};
use support::made::{after, backup, built, firmware, installed, newer};
use support::{profile, Reader};

const TABLE: std::ops::Range<usize> = 0x8000..0x9000;
const RECORD: std::ops::Range<usize> = 0xFC_E000..0xFD_0000;

/// After an install by the inkswitch of 2026-12-29: as sold, and as it is since.
fn earlier(slots: [bool; 2]) -> (Vec<u8>, Vec<u8>) {
    let (sold, mut now) = installed(slots, 0);
    let mut parts = profile().installed;
    parts.iter_mut().find(|p| p.label == "littlefs").unwrap().subtype = 0x82;
    let table = table::build(&parts).unwrap();
    assert!(now[0x8000..0x8C00] != table[..], "the types are the same");
    now[0x8000..0x8C00].copy_from_slice(&table);
    (sold, now)
}

fn look(flash: &[u8]) -> Report {
    inside(&[profile()], "ESP32-S3", flash.to_vec())
}

/// Cut early in this write: all of its place is erased, and 16 bytes are written. The bytes of a write are filled up to whole
/// sectors, so half of them may be all that counts.
fn cut_in(flash: &[u8], write: &Write) -> Vec<u8> {
    let (mut cut, range) = (flash.to_vec(), write.range());
    cut[range.clone()].fill(0xFF);
    cut[range.start..range.start + 16].copy_from_slice(&write.bytes[..16]);
    cut
}

/// A run after this cut ends as one without a cut. The record is not compared: the menu may write its own in between.
fn goes_on(what: &str, now: &[u8], cut: &[u8], steps: &Steps) {
    let writes = steps.writes("yes").unwrap();
    let begin = steps.done(backup(now).before(), cut).unwrap_or_else(|| panic!("{what}: no run goes on"));
    let (got, end) = (after(cut, &writes[begin..]), after(now, writes));
    assert!(got[..RECORD.start] == end[..RECORD.start] && got[RECORD.end..] == end[RECORD.end..], "{what}");
}

/// The table with the mark on both slots, and all else as before.
fn marked() -> Vec<u8> {
    let mut parts = profile().installed;
    for p in &mut parts {
        match p.label.as_str() {
            "littlefs" => p.subtype = 0x82,
            "app0" | "app1" => p.flags = table::READONLY,
            _ => {}
        }
    }
    table::build(&parts).unwrap()
}

/// Goes through the list, and through a run that goes on after a cut in each write.
fn holds(what: &str, now: &[u8], steps: &Steps) {
    let writes: &[Write] = steps.writes("yes").unwrap();
    assert!(!writes.is_empty(), "{what}: nothing to do");
    let mut flash = now.to_vec();
    for (n, write) in writes.iter().enumerate() {
        let range = write.range();
        let last = n + 1 == writes.len();
        assert_eq!(range.start < TABLE.end && range.end > TABLE.start, last, "{what}: write {n}");
        let cut = cut_in(&flash, write);
        goes_on(&format!("{what}: write {n}"), now, &cut, steps);
        write.apply(&mut flash);
    }
    assert_eq!(steps.done(backup(now).before(), &flash), Some(writes.len()), "{what}");
    assert!(flash[0x8000..0x8C00] == marked()[..], "{what}: the table is another one");
    assert_eq!(look(&flash).inkswitch, Some(Inkswitch::Whole), "{what}");
}

fn released() -> Released {
    Released::new(&profile(), Reader::as_sold().revisions(), &firmware("three", 20_000)).unwrap()
}

#[test]
fn add_marks_the_slots() {
    for (slots, to) in [([true, true], 0), ([true, true], 1), ([true, false], 1)] {
        let (_, now) = earlier(slots);
        let got = add::plan(&profile(), &backup(&now), &released(), "Three", Some(to), "").unwrap();
        holds(&format!("add to {to} of {slots:?}"), &now, &got.steps);
    }
}

#[test]
fn update_marks_the_slots() {
    let (_, now) = earlier([true, true]);
    holds("update", &now, &update::plan(&profile(), &backup(&now), &newer(), "").unwrap().steps);
}

#[test]
fn setup_marks_the_slots() {
    let new = released();
    for slots in [[true, true], [true, false]] {
        let (_, now) = earlier(slots);
        let kept = [Choice::Keep(Some("One")), Choice::Keep(Some("Two"))];
        for (slot, what) in ["first", "second"].into_iter().enumerate() {
            if slot == 0 && !slots[1] {
                continue; // the only firmware would go
            }
            let mut choices = kept;
            choices[slot] = Choice::New(&new, "Three");
            let wish = Wish { choices, start: Some(0) };
            let data = Data { known: &[], rules: "" };
            let got = setup::plan(&profile(), &look(&now), &backup(&now), &built(), wish, data).unwrap();
            assert_eq!(got.originals, None);
            holds(&format!("setup, {what} of {slots:?}"), &now, &got.steps);
        }
    }
}

/// The one that takes inkswitch off brings the shipped table back, as it does from the newer type.
#[test]
fn remove_brings_the_shipped_table() {
    let (sold, now) = earlier([true, true]);
    for keep in [0, 1] {
        let got = remove::plan(&profile(), &backup(&now), &backup(&sold), keep, "").unwrap();
        let writes = got.steps.writes("yes").unwrap();
        assert_eq!(writes.iter().filter(|w| w.part == Part::Table).count(), 1);
        let flash = after(&now, writes);
        assert!(flash[TABLE] == sold[TABLE]);
        assert_eq!(look(&flash).layout, Some(Layout::Shipped));
        for (n, write) in writes.iter().enumerate() {
            let cut = cut_in(&after(&now, &writes[..n]), write);
            goes_on(&format!("remove, keep {keep}: write {n}"), &now, &cut, &got.steps);
        }
    }
}
