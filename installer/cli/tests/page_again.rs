//! A set-up that was cut off, and a page that goes on with the list it kept: the reader ends as if nothing was cut.
#![cfg(all(unix, feature = "untried"))]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod led;
mod sent;
#[path = "../../core/tests/support/mod.rs"]
mod support;

use inkswitch_web::{Plan, Work};
use led::{checked, each, go, planned, starts};
use sha2::{Digest, Sha256};
use support::made::OTADATA;
use support::Reader;

type Files<'a> = [Option<&'a [u8]>; 2];

/// The list as the page keeps it, before the first write.
fn kept(reader: &Reader, files: Files) -> Vec<u8> {
    planned(reader, files).0.unwrap().list().unwrap()
}

/// What the page opened anew makes of a list. `low` is a part of the reader's address.
fn again(reader: &Reader, list: &[u8], low: u32) -> Option<Plan> {
    let check = checked(reader);
    let mut owner = check.owner().unwrap();
    for word in [low, 0x0200] {
        owner.answer(Some(word.to_le_bytes().to_vec()));
    }
    check.go_on(list, &owner)
}

fn work(reader: &Reader, list: &[u8]) -> Work {
    again(reader, list, 0xAB).unwrap().begin("yes").unwrap()
}

fn first_run(reader: &Reader, files: Files) -> Work {
    planned(reader, files).0.unwrap().begin("yes").unwrap()
}

/// The pieces at which a write begins and ends, of all that a set-up writes.
fn edges(writes: &[(u32, u32)]) -> Vec<usize> {
    let of = |i: usize| writes.get(i).map(|write| write.0);
    (0..writes.len()).filter(|i| *i == 0 || of(*i) != of(i - 1) || of(*i) != of(i + 1)).collect()
}

#[test]
fn a_cut_at_each_write_ends_as_if_there_was_none() {
    each(|name, reader, files| {
        let (list, mut whole) = (kept(reader, files), reader.clone());
        let all = go(&mut first_run(reader, files), &mut whole, None).writes;
        for at in edges(&all) {
            let mut cut = reader.clone();
            assert_eq!(go(&mut first_run(reader, files), &mut cut, Some(at)).end.kind, "stopped");
            let ended = go(&mut work(&cut, &list), &mut cut, None);
            assert_eq!(ended.end.kind, "done", "{name}, piece {at}: {:?}", ended.end);
            // The quarter that arrived can be all that a write has beside erased flash. Then it goes on with the next one.
            let is_next = |write: &(u32, u32)| (all[at].0..=all[at].0 + 1).contains(&write.0);
            assert!(ended.writes.first().is_none_or(is_next), "{name}, piece {at}: it goes on somewhere else");
            assert!(cut.flash == whole.flash, "{name}, piece {at}: the reader ends in another way");
        }
        // Nothing is left to write, and a reader to which nothing was written gets all of it.
        let ended = go(&mut work(&whole, &list), &mut whole.clone(), None);
        assert_eq!((ended.end.kind.as_str(), ended.writes.len()), ("done", 0), "{name}");
        assert_eq!(go(&mut work(reader, &list), &mut reader.clone(), None).writes, all, "{name}");
    });
}

/// A second cut, in the same write and in each later one.
#[test]
fn it_can_be_cut_again() {
    let (new, (_, reader)) = (led::new(), starts().swap_remove(0));
    let files = [Some(&new[0][..]), Some(&new[1][..])];
    let (list, mut whole) = (kept(&reader, files), reader.clone());
    let all = go(&mut first_run(&reader, files), &mut whole, None).writes;
    std::thread::scope(|side| {
        for first in edges(&all) {
            let (reader, list, whole) = (&reader, &list, &whole);
            side.spawn(move || {
                let mut once = reader.clone();
                go(&mut first_run(reader, files), &mut once, Some(first));
                let left = go(&mut work(&once, list), &mut once.clone(), None).writes;
                for second in edges(&left) {
                    let mut twice = once.clone();
                    assert_eq!(go(&mut work(&twice, list), &mut twice, Some(second)).end.kind, "stopped");
                    assert_eq!(go(&mut work(&twice, list), &mut twice, None).end.kind, "done");
                    assert!(twice.flash == whole.flash, "cut at {first} and {second}");
                }
            });
        }
    });
}

#[test]
fn a_reader_that_was_used_since_and_another_one_are_not_written() {
    let (new, (_, reader)) = (led::new(), starts().swap_remove(0));
    let files = [None, Some(&new[0][..])];
    let (list, mut cut) = (kept(&reader, files), reader.clone());
    go(&mut first_run(&reader, files), &mut cut, Some(0));
    assert!(again(&cut, &list, 0xAC).is_none(), "another reader");
    assert!(again(&cut, &list, 0xAB).unwrap().begin("no").is_none());

    // The owner chose in the boot menu since, or a firmware updated itself.
    cut.flash[OTADATA] ^= 1;
    let (ended, before) = (go(&mut work(&cut, &list), &mut cut.clone(), None), cut.flash.clone());
    assert_eq!((ended.end.kind.as_str(), ended.end.state.as_deref()), ("stopped", Some("untouched")));
    assert!(ended.writes.is_empty() && cut.flash == before);
}

/// The page asks this before it speaks of a cut.
#[test]
fn a_look_tells_a_cut_from_a_reader_with_nothing_or_all_of_it() {
    each(|name, reader, files| {
        let (list, mut whole) = (kept(reader, files), reader.clone());
        let looked = |reader: &Reader| {
            let mut now = reader.clone();
            let ended = go(&mut again(reader, &list, 0xAB).unwrap().look().unwrap(), &mut now, None);
            assert!(ended.writes.is_empty() && now.flash == reader.flash, "{name}");
            (ended.end.kind, ended.end.state)
        };
        let found = |state: &str| ("found".to_owned(), Some(state.to_owned()));
        assert_eq!(looked(reader), found("untouched"), "{name}");
        let all = go(&mut first_run(reader, files), &mut whole, None).writes;
        for at in edges(&all) {
            let mut cut = reader.clone();
            go(&mut first_run(reader, files), &mut cut, Some(at));
            // What is missing of the last write can be erased flash.
            let is_all = at + 1 == all.len() && cut.flash == whole.flash;
            assert!(is_all || looked(&cut) == found("cut"), "{name}, piece {at}");
        }
        assert_eq!(looked(&whole), ("done".to_owned(), None), "{name}");
    });
    assert!(planned(&starts()[0].1, [None, Some(&led::new()[0][..])]).0.unwrap().look().is_none(), "only a kept list");
}

/// What is damaged, or of another format, is no list. Else a page would write what nobody said yes to.
#[test]
fn only_the_list_as_it_was_kept_counts() {
    let (new, (_, reader)) = (led::new(), starts().swap_remove(0));
    let list = kept(&reader, [None, Some(&new[0][..])]);
    let is_read = |bytes: &[u8]| again(&reader, bytes, 0xAB).is_some();
    assert!(is_read(&list));
    for at in [0, 7, 8, 40, list.len() / 2, list.len() - 33, list.len() - 1] {
        let mut wrong = list.clone();
        wrong[at] ^= 1;
        assert!(!is_read(&wrong), "byte {at}");
    }
    assert!(!is_read(&[]) && !is_read(&list[..list.len() - 1]));
    // With a right checksum: another format, and something behind the end.
    let sealed = |mut bytes: Vec<u8>| {
        let sum = Sha256::digest(&bytes);
        bytes.extend(sum);
        bytes
    };
    let body = &list[..list.len() - 32];
    assert!(is_read(&sealed(body.to_vec())));
    let mut later = body.to_vec();
    later[7] = b'2';
    assert!(!is_read(&sealed(later)) && !is_read(&sealed([body, &[0]].concat())));
}

/// Passwords are in the settings, and the owner is told of the backup alone that it has them.
#[test]
fn nothing_of_the_settings_is_kept() {
    each(|name, reader, files| {
        let mut reader = reader.clone();
        let secret = b"a network and its password";
        for place in [0x9000, 0xFD_0000, 0xFE_4000] {
            reader.flash[place + 0x100..][..secret.len()].copy_from_slice(secret);
        }
        let list = kept(&reader, files);
        assert!(!list.windows(secret.len()).any(|bytes| bytes == secret), "{name}");
    });
}
