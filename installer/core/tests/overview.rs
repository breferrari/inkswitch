//! What an owner sees of a reader, for each state that a slot can be in.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use inkswitch_core::apart::{Keeps, Pair};
use inkswitch_core::overview::{Holds, Overview, Purpose, Slot, Update};
use sha2::{Digest, Sha256};
use support::made::{entry, firmware, holding, images, installed, seal, sold, FIRST, NEW_SECOND, OTADATA, SECOND};
use support::{mark_of_another, marks, profile, Reader};

const UNDEFINED: u32 = u32::MAX;
const RULES: &str = "library \"a_library\"\nversion \"Known\" \"Known version: \"\n";

/// Its app description says this name and this version.
fn calling_itself(name: &[u8], version: &[u8]) -> Vec<u8> {
    let mut image = firmware("x", 5000);
    for (at, text) in [(48, version), (80, name)] {
        image[at..at + 32].fill(0);
        image[at..at + text.len()].copy_from_slice(text);
    }
    seal(&mut image);
    image
}

fn seen(reader: &Reader) -> Overview {
    let report = reader.check().0;
    assert_eq!(report.refusals, []);
    reader.overview(RULES).0
}

fn texts(slot: &Slot) -> (Option<&str>, Option<&str>) {
    (slot.name.as_deref(), slot.version.as_deref())
}

#[test]
fn two_versions_of_one_firmware_are_told_from_two_firmwares() {
    let built_with = |mut image: Vec<u8>, idf: &[u8]| {
        image[144..176].fill(0);
        image[144..144 + idf.len()].copy_from_slice(idf);
        seal(&mut image);
        image
    };
    let first = built_with(calling_itself(b"reader", b"1.0"), b"v5.5.1");
    let second = built_with(calling_itself(b"reader", b"1.1"), b"v4.4.7");
    let other = calling_itself(b"another", b"1.0");
    let both = |two: [&Vec<u8>; 2]| seen(&sold([Some(two[0]), Some(two[1])], [None, None]));
    let one = both([&first, &second]);
    assert_eq!(one.pair, Some(Pair::One("reader".to_owned())));
    assert_eq!([one.slots[0].keeps, one.slots[1].keeps], [Some(Keeps::Yes), Some(Keeps::No)]);
    assert_eq!(both([&first, &other]).pair, Some(Pair::Two));
    assert_eq!(both([&first, &firmware("says nothing", 5000)]).pair, Some(Pair::Unsaid));
    assert_eq!(seen(&sold([Some(&first), None], [None, None])).pair, None);
}

#[test]
fn one_firmware_two_and_none() {
    let (known, own) = (firmware("Known version: 2.1", 0x2_0000), calling_itself(b"reader", b"0.3.1"));
    let one = seen(&sold([Some(&known), None], [None, None]));
    assert_eq!(texts(&one.slots[0]), (Some("Known"), Some("2.1")));
    assert_eq!((one.slots[0].holds, one.slots[0].starts), (Holds::Whole, true));
    assert_eq!(one.slots[0].sha256, Some(Sha256::digest(&known).into()));
    let nothing = Slot {
        holds: Holds::Nothing,
        name: None,
        version: None,
        update: None,
        starts: false,
        sha256: None,
        own: None,
        for_another: None,
        keeps: None,
    };
    assert_eq!(one.slots[1], nothing);

    let two = seen(&sold([Some(&known), Some(&own)], [None, Some((2, UNDEFINED))]));
    assert_eq!(texts(&two.slots[1]), (Some("reader"), Some("0.3.1")));
    assert_eq!([two.slots[0].starts, two.slots[1].starts], [false, true]);
    let none = seen(&sold([None, None], [None, None]));
    assert_eq!(none.slots, [nothing.clone(), nothing]);
}

/// A library's name and version say nothing about the firmware.
#[test]
fn a_firmware_that_does_not_say_its_name() {
    let seen = seen(&sold([Some(&firmware("nothing", 5000)), None], [None, None]));
    assert_eq!((texts(&seen.slots[0]), seen.slots[0].holds), ((None, None), Holds::Whole));
}

/// Somebody else wrote the names into the flash. What the menu could not show is not passed on.
#[test]
fn a_name_that_cannot_be_shown_is_none() {
    let right_to_left = "\u{202e}cba".as_bytes();
    for bad in [&b"two\nlines"[..], b" a space", right_to_left, b"\x1b[2J", b"tab\there", "schön".as_bytes()] {
        let seen = seen(&sold([Some(&calling_itself(bad, bad)), None], [None, None]));
        assert_eq!(texts(&seen.slots[0]), (None, None), "{bad:?}");
    }
    let markup = seen(&sold([Some(&calling_itself(b"<b onclick=x>Yes</b>", &[b'9'; 32])), None], [None, None]));
    assert_eq!(texts(&markup.slots[0]), (Some("<b onclick=x>Yes</b>"), Some(&"9".repeat(32)[..])));
}

#[test]
fn trial_undone_damaged_and_unread_are_told_apart() {
    let (one, two) = (firmware("one", 5000), firmware("two", 9000));
    let with = |second: &[u8], state| seen(&sold([Some(&one), Some(second)], [Some((1, 2)), Some((2, state))])).slots;
    for state in [0, 1] {
        let slots = with(&two, state);
        assert_eq!(slots[1].update, Some(Update::OnTrial));
        assert!(!slots[0].starts && !slots[1].starts, "it decides itself at the next start");
    }
    for state in [3, 4] {
        let slots = with(&two, state);
        assert_eq!((slots[1].update, slots[1].holds), (Some(Update::Undone), Holds::Whole));
        assert!(slots[0].starts && slots[0].update.is_none());
    }
    let mut changed = two.clone();
    changed[3000] ^= 1;
    let (cut, other_chip) = (&two[..5000], {
        let mut image = two.clone();
        image[12] = 5;
        seal(&mut image);
        image
    });
    for damaged in [&changed[..], cut, &other_chip] {
        let slots = with(damaged, UNDEFINED);
        assert_eq!((slots[1].holds, texts(&slots[1]), slots[1].sha256), (Holds::Damaged, (None, None), None));
        assert!(slots[0].starts, "a loader goes on to the other one");
    }
    let mut reader = sold([Some(&one), Some(&two)], [Some((1, 2)), Some((2, 2))]);
    reader.gaps.push(SECOND + 0x2000..SECOND + 0x2100);
    let slots = seen(&reader).slots;
    assert_eq!((slots[1].holds, texts(&slots[1])), (Holds::Unread, (None, None)));
    assert_eq!(slots[0].holds, Holds::Whole);
}

/// The owner's name counts, and only for the very image that it was given to.
#[test]
fn with_inkswitch_the_record_gives_the_names() {
    let mut reader = Reader::installed();
    reader.flash = installed([true, true], 1).1;
    let slots = seen(&reader).slots;
    assert_eq!([texts(&slots[0]).0, texts(&slots[1]).0], [Some("One"), Some("Two")]);
    assert_eq!([slots[0].starts, slots[1].starts], [false, true]);
    // An update that the menu has not seen yet is another image.
    let new = firmware("Known version: 3", 9000);
    reader.put(NEW_SECOND, &new);
    assert_eq!(texts(&seen(&reader).slots[1]), (Some("Known"), Some("3")));
    // An undone one that the record knows was told of. It may have been the firmware before.
    reader.flash = installed([true, true], 0).1;
    reader.put(OTADATA + 0x1000, &entry(2, 4));
    assert_eq!(seen(&reader).slots[1].update, Some(Update::Undone));
}

#[test]
fn nothing_of_the_firmwares_own_is_asked_for() {
    let mut there = Reader::installed();
    there.flash = installed([true, true], 0).1;
    let [one, two] = images();
    for reader in [sold([Some(&one), Some(&two)], [None, None]), there] {
        let (overview, asked) = reader.overview(RULES);
        let place = |purpose| overview.places.iter().filter(move |p| p.purpose == purpose);
        let own: Vec<_> = [Purpose::Settings, Purpose::Files, Purpose::Crash].into_iter().flat_map(place).collect();
        assert_eq!(own.len(), 3);
        for (range, slot) in &asked {
            let (from, to) = (range.offset(), range.offset() + range.length());
            assert!(own.iter().all(|p| to <= p.offset || from >= p.offset + p.size), "{range:?}");
            assert_eq!(slot.is_some(), from >= FIRST as u32 && from < 0xF5_0000, "{range:?}");
        }
        // To the end of each firmware and no further.
        let length: u32 = asked.iter().filter(|(_, slot)| slot.is_some()).map(|(r, _)| r.length()).sum();
        let whole: usize = [&one, &two].iter().map(|i| i.len().next_multiple_of(4096)).sum();
        assert_eq!(length as usize, whole);
    }
}

#[test]
fn every_part_has_its_purpose() {
    use Purpose::{Choice, Crash, Files, Menu, Record, Settings, Slot};
    let purposes = |reader: &Reader| reader.overview(RULES).0.places.iter().map(|p| p.purpose).collect::<Vec<_>>();
    assert_eq!(purposes(&Reader::as_sold()), [Settings, Choice, Slot, Slot, Files, Crash]);
    assert_eq!(purposes(&Reader::installed()), [Settings, Choice, Slot, Slot, Menu, Record, Files, Crash]);
}

/// Only the firmware itself counts. Behind its end the slot can still hold the rest of a longer one that was there before.
#[test]
fn a_firmware_that_was_built_for_another_model_is_told_by_its_mark() {
    let (other, own) = (mark_of_another(), marks().into_iter().find(|mark| mark.model == profile().model).unwrap());
    let plain = holding(&[]);
    let mut behind = plain.clone();
    behind.extend_from_slice(format!("\0{}\0", other.text).as_bytes());
    for (image, says) in [
        (holding(&[&other.text]), Some(&other)),
        (holding(&[&other.text, &own.text]), None),
        (holding(&[&own.text]), None),
        (behind, None),
        (plain, None),
    ] {
        let seen = seen(&sold([None, Some(&image)], [None, None]));
        assert_eq!(seen.slots[1].holds, Holds::Whole);
        assert_eq!((seen.slots[0].for_another.as_ref(), seen.slots[1].for_another.as_ref()), (None, says));
    }
}
