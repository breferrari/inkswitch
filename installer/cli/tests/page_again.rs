//! A set-up that was cut off, and a page opened anew: it finds out what was begun, and the reader ends as if nothing was cut.
#![cfg(all(unix, feature = "untried"))]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod led;
mod sent;
#[path = "../../core/tests/support/mod.rs"]
mod support;

use inkswitch_web::{Again, Next};
use led::{checked, description, each, go, go_until, new, planned, starts};
use sent::ADDRESS;
use support::made::{built, newer, OTADATA};
use support::Reader;

type Files<'a> = [Option<&'a [u8]>; 2];

/// Gives the page the backup and the files, the last one first.
fn again(reader: &Reader, saved: &[u8], files: Files) -> Result<Again, String> {
    let check = checked(reader);
    let mut given = files.into_iter().flatten().rev().map(|bytes| check.file(bytes));
    let built = built();
    check.go_on(saved.to_vec(), description(saved), built.loader, built.menu, given.next(), given.next())
}

/// Answers the look. It has no write to ask for.
fn look(again: &mut Again, reader: &Reader, address: [u32; 2]) -> Next {
    loop {
        let next = again.next().unwrap();
        let range = next.offset as usize..(next.offset + next.length) as usize;
        match next.kind.as_str() {
            "word" => {
                let at = ADDRESS.iter().position(|a| *a == next.offset).unwrap();
                again.word(Some(address[at].to_le_bytes().to_vec()));
            }
            "compare" => again.holds(reader.flash[range] == again.bytes()),
            "read" => again.read(reader.flash[range].to_vec()),
            _ => return next,
        }
    }
}

const OWN: [u32; 2] = [0xAB, 0x0200];

fn looked(reader: &Reader, saved: &[u8], files: Files) -> Again {
    let mut again = again(reader, saved, files).unwrap();
    let end = look(&mut again, reader, OWN);
    assert_eq!((end.kind.as_str(), end.why, end.restarts), ("done", None, false));
    again
}

/// The names to go on with: those on the reader, and what the owner typed at first for the rest.
fn named(again: &Again, way: usize, names: &[String; 2]) -> [String; 2] {
    let named = again.named(way).unwrap();
    for (naming, name) in named.iter().zip(names) {
        assert!(!naming.fixed || naming.name == *name, "{naming:?} is not {name}");
    }
    names.clone()
}

fn cut_reader(reader: &Reader, files: Files, cut: (usize, usize)) -> Reader {
    let mut cut_off = reader.clone();
    let end = go_until(&mut planned(reader, files).0.unwrap().begin("yes").unwrap(), &mut cut_off, Some(cut)).end;
    assert_eq!((end.kind.as_str(), end.restarts), ("stopped", false));
    cut_off
}

/// The pieces at which a write begins and ends, of all that a set-up writes.
fn edges(writes: &[(u32, u32)]) -> Vec<usize> {
    let of = |i: usize| writes.get(i).map(|write| write.0);
    (0..writes.len()).filter(|i| *i == 0 || of(*i) != of(i - 1) || of(*i) != of(i + 1)).collect()
}

#[test]
fn a_cut_at_each_write_ends_as_if_there_was_none() {
    each(|name, reader, files| {
        let (plan, names) = planned(reader, files);
        let mut whole = reader.clone();
        let all = go(&mut plan.unwrap().begin("yes").unwrap(), &mut whole, None);
        assert!(all.end.restarts);
        let mut fixed = 0;
        for at in edges(&all.writes) {
            let mut cut = cut_reader(reader, files, (at, 4));
            let again = looked(&cut, &reader.flash, files);
            assert_eq!(again.found().as_deref(), Some("here"), "{name}, piece {at}");
            let way = again.fitting()[0];
            let names = named(&again, way, &names);
            fixed = fixed.max(again.named(way).unwrap().iter().filter(|n| n.fixed).count());
            let plan = again.plan(way, &names[0], &names[1]).unwrap();
            assert_eq!(plan.sets(), planned(reader, files).0.unwrap().sets(), "{name}: another list");
            let ended = go(&mut plan.begin("yes").unwrap(), &mut cut, None);
            assert_eq!((ended.end.kind.as_str(), ended.end.restarts), ("done", true), "{name}, piece {at}");
            assert!(cut.flash == whole.flash, "{name}, piece {at}: the reader ends in another way");
        }
        assert_eq!(fixed, 2, "{name}: the reader had both names at the end");
        // All of it is there, so nothing is left.
        let again = looked(&whole, &reader.flash, files);
        assert_eq!(again.found().as_deref(), Some("here"));
        let plan = again.plan(again.fitting()[0], &names[0], &names[1]).unwrap();
        assert!(plan.is_over());
    });
}

/// A second cut, in the same piece and in each later write.
#[test]
fn it_can_be_cut_again() {
    let new = new();
    let (_, reader) = starts().swap_remove(0);
    let files = [Some(&new[0][..]), Some(&new[1][..])];
    let (plan, names) = planned(&reader, files);
    let mut whole = reader.clone();
    let all = go(&mut plan.unwrap().begin("yes").unwrap(), &mut whole, None).writes;
    std::thread::scope(|side| {
        for first in edges(&all) {
            let (reader, names, whole) = (&reader, &names, &whole);
            side.spawn(move || {
                let once = cut_reader(reader, files, (first, 4));
                let begin = |cut: &Reader| {
                    let again = looked(cut, &reader.flash, files);
                    let way = again.fitting()[0];
                    again.plan(way, &names[0], &names[1]).unwrap().begin("yes").unwrap()
                };
                let left = go(&mut begin(&once), &mut once.clone(), None).writes;
                for second in edges(&left) {
                    let mut twice = once.clone();
                    assert_eq!(go(&mut begin(&twice), &mut twice, Some(second)).end.kind, "stopped");
                    assert_eq!(go(&mut begin(&twice), &mut twice, None).end.kind, "done");
                    assert!(twice.flash == whole.flash, "cut at {first} and {second}");
                }
            });
        }
    });
}

/// After the erase and before the first byte nothing says which of two files was on its way.
#[test]
fn the_owner_is_asked_where_the_reader_cannot_tell() {
    let new = new();
    let (_, reader) = starts().swap_remove(4); // the slot has a firmware, so an erase changes it
    for files in [[&new[0][..], &new[1][..]], [&new[1][..], &new[0][..]]] {
        let files = files.map(Some);
        let (plan, names) = planned(&reader, files);
        let mut whole = reader.clone();
        go(&mut plan.unwrap().begin("yes").unwrap(), &mut whole, None);
        let mut cut = cut_reader(&reader, files, (0, 0));
        let again = looked(&cut, &reader.flash, files);
        assert_eq!(again.found().as_deref(), Some("either"));
        let ways = again.fitting();
        let says = |way: usize| again.named(way).unwrap().into_iter().map(|n| n.version).collect::<Vec<_>>();
        assert_eq!(ways.len(), 2);
        assert!(says(ways[0]).iter().rev().eq(says(ways[1]).iter()));
        let wanted = planned(&reader, files).0.unwrap().sets().unwrap().after;
        let is_wanted = |way: &&usize| again.named(**way).unwrap()[0].says == wanted[0].name;
        let way = *ways.iter().find(is_wanted).unwrap();
        let plan = again.plan(way, &names[0], &names[1]).unwrap();
        assert_eq!(go(&mut plan.begin("yes").unwrap(), &mut cut, None).end.kind, "done");
        assert!(cut.flash == whole.flash);
        // With a quarter of a piece there is no doubt.
        let again = looked(&cut_reader(&reader, files, (0, 4)), &reader.flash, files);
        assert_eq!(again.found().as_deref(), Some("here"));
    }
}

#[test]
fn a_reader_that_is_as_its_backup_has_nothing_begun() {
    each(|name, reader, files| {
        let again = looked(reader, &reader.flash, files);
        assert_eq!(again.found().as_deref(), Some("nothing"), "{name}");
        assert!(again.fitting().is_empty() && !again.is_of_another_page());
    });
}

/// The backup that was made after the cut is refused, or it is what the reader has.
#[test]
fn the_backup_from_after_the_cut_begins_nothing() {
    each(|name, reader, files| {
        let mut whole = reader.clone();
        let all = go(&mut planned(reader, files).0.unwrap().begin("yes").unwrap(), &mut whole, None).writes;
        for at in edges(&all) {
            let cut = cut_reader(reader, files, (at, 4));
            if let Ok(mut again) = again(&cut, &cut.flash, files) {
                look(&mut again, &cut, OWN);
                assert_eq!(again.found().as_deref(), Some("nothing"), "{name}, piece {at}");
            }
        }
    });
}

#[test]
fn another_reader_other_files_and_other_builds_are_told_apart() {
    let new = new();
    let (_, reader) = starts().swap_remove(0);
    let files = [None, Some(&new[0][..])];
    let whole = {
        let mut whole = reader.clone();
        go(&mut planned(&reader, files).0.unwrap().begin("yes").unwrap(), &mut whole, None).writes
    };
    let last = whole.len() - 1;
    let cut = cut_reader(&reader, files, (last, 4));

    let mut other = again(&cut, &reader.flash, files).unwrap();
    let end = look(&mut other, &cut, [0xAC, 0x0200]);
    assert_eq!((end.kind.as_str(), end.restarts), ("stopped", false));
    assert!(end.why.unwrap().contains("another reader") && other.found().is_none());

    let wrong = looked(&cut, &reader.flash, [None, Some(&new[1][..])]);
    assert_eq!((wrong.found().as_deref(), wrong.is_of_another_page()), (Some("neither"), false));
    assert!(wrong.plan(0, "one", "four").is_err() && wrong.named(7).is_err());

    // The page was made anew since, with another loader and menu app.
    let check = checked(&cut);
    let built = newer();
    let (saved, text) = (reader.flash.clone(), description(&reader.flash));
    let mut later = check.go_on(saved, text, built.loader, built.menu, Some(check.file(&new[0])), None).unwrap();
    look(&mut later, &cut, OWN);
    assert_eq!((later.found().as_deref(), later.is_of_another_page()), (Some("neither"), true));

    // The owner chose in the boot menu since, or a firmware updated itself.
    let mut chosen = cut.clone();
    chosen.flash[OTADATA] ^= 1;
    let changed = looked(&chosen, &reader.flash, files);
    assert_eq!((changed.found().as_deref(), changed.is_of_another_page()), (Some("neither"), false));
}

/// A record that was cut says nothing, so the owner can give other names. One that is there stays.
#[test]
fn a_name_that_the_reader_has_stays() {
    let new = new();
    let (_, reader) = starts().swap_remove(4);
    let files = [None, Some(&new[0][..])];
    let mut whole = reader.clone();
    let all = go(&mut planned(&reader, files).0.unwrap().begin("yes").unwrap(), &mut whole, None).writes;
    let record = |at: &usize| (0xFC_E000..0xFD_0000).contains(&all[*at].1);
    let first = (0..all.len()).find(record).unwrap();
    let mut cut = cut_reader(&reader, files, (first, 0));
    let again = looked(&cut, &reader.flash, files);
    assert_eq!(again.found().as_deref(), Some("here"), "piece {first} of {all:x?}");
    let way = again.fitting()[0];
    assert!(again.named(way).unwrap().iter().all(|n| !n.fixed));
    let plan = again.plan(way, "Mine", "Another").unwrap();
    assert_eq!(go(&mut plan.begin("yes").unwrap(), &mut cut, None).end.kind, "done");
    let slots = checked(&cut).overview().unwrap().slots;
    assert_eq!([slots[0].name.as_deref(), slots[1].name.as_deref()], [Some("Mine"), Some("Another")]);

    let cut = cut_reader(&reader, files, (all.len() - 1, 4));
    let again = looked(&cut, &reader.flash, files);
    let way = again.fitting()[0];
    let named = again.named(way).unwrap();
    assert!(named.iter().any(|n| n.fixed));
    let typed = [0, 1].map(|slot| if named[slot].fixed { "Another" } else { "Mine" });
    assert!(again.plan(way, typed[0], typed[1]).err().unwrap().contains("another name"));
}
