//! Which revisions of a chip an image may go to, on the cases that the real loader and the menu app get too.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use inkswitch_core::add::{AddRefusal, Released};
use inkswitch_core::backup::Description;
use inkswitch_core::inside;
use inkswitch_core::restore::{between, RestoreRefusal, Target};
use support::made::{described, firmware, seal, sold};
use support::{cases, profile, value, Reader};

/// The places in `Reader::fuses`.
const LIFTED: usize = 5;
const MINOR: usize = 6;
const MAJOR: usize = 7;

fn number(text: &str) -> u16 {
    text.parse().unwrap()
}

/// A reader whose chip is as the case has it. All the bits that say something else are set.
fn reader(lines: &[String]) -> Reader {
    let (chip, block) = (number(value(lines, "chip").unwrap()), u32::from(number(value(lines, "block").unwrap())));
    let lifted = match value(lines, "lifted").unwrap() {
        "none" => 0,
        "chip" => 1,
        "block" => 2,
        other => panic!("{other}"),
    };
    let mut reader = Reader::as_sold();
    reader.flash_id.as_mut().unwrap().revision = format!("v{}.{}", chip / 100, chip % 100);
    reader.fuses[LIFTED] = Some(!0b11 | lifted);
    reader.fuses[MINOR] = Some(!(0b111 << 24) | ((block % 100) << 24));
    reader.fuses[MAJOR] = Some(!0b11 | (block / 100));
    reader
}

fn image(lines: &[String]) -> Vec<u8> {
    let mut image = firmware("one", 9000);
    // The chip's limits are in the header, and the fuse block's in the app description, behind two headers.
    for (key, at) in [("chip-limits", 15), ("block-limits", 32 + 176)] {
        let (lowest, highest) = value(lines, key).unwrap().split_once(' ').unwrap();
        image[at..at + 2].copy_from_slice(&number(lowest).to_le_bytes());
        image[at + 2..at + 4].copy_from_slice(&number(highest).to_le_bytes());
    }
    seal(&mut image);
    image
}

#[test]
fn as_the_loader_has_it() {
    let cases = cases("revisions.txt");
    assert!(cases.len() >= 12);
    for (name, lines) in &cases {
        let (reader, image) = (reader(lines), image(lines));
        let starts = match value(lines, "starts") {
            Some("yes") => true,
            Some("no") => false,
            other => panic!("{name}: {other:?}"),
        };
        let revisions = reader.revisions();
        assert!(revisions.is_some());
        let got = Released::new(&profile(), revisions, &image).map(|_| ());
        assert_eq!(got, if starts { Ok(()) } else { Err(AddRefusal::OtherRevision) }, "{name}: add");

        // The backup of another reader with this firmware, in each slot.
        for images in [[Some(&image[..]), None], [None, Some(&image[..])]] {
            let holds = inside(&[profile()], "ESP32-S3", sold(images, [None, None]).flash);
            let from = Description { mac: "one".to_owned(), ..described(&[]) };
            let to = Target { mac: "other", revisions, model: holds.model.as_deref() };
            let want = if starts { Ok(()) } else { Err(RestoreRefusal::Revision) };
            assert_eq!(between(&from, &holds, to), want, "{name}: restore");
            let unknown = Target { revisions: None, ..to };
            assert_eq!(between(&from, &holds, unknown), Err(RestoreRefusal::UnknownRevision), "{name}");
        }
    }
}

/// Without one of them nobody knows what the loader would do. check has nothing against such a reader, so that it can
/// still be restored.
#[test]
fn a_revision_that_cannot_be_read() {
    for word in [LIFTED, MINOR, MAJOR] {
        let mut reader = Reader::as_sold();
        reader.fuses[word] = None;
        assert_eq!(reader.revisions(), None);
        assert_eq!(reader.check().0, Reader::as_sold().check().0);
    }
    for revision in ["", "0.2", "v0", "vx.y", "v700.0"] {
        let mut reader = Reader::as_sold();
        revision.clone_into(&mut reader.flash_id.as_mut().unwrap().revision);
        assert_eq!(reader.revisions(), None, "{revision}");
    }
}

/// The words have more in them than the revisions. None of that is in what check gives out.
#[test]
fn nothing_else_of_the_words_is_told() {
    let mut full = Reader::as_sold();
    full.fuses[LIFTED] = Some(!0b11);
    full.fuses[MINOR] = Some(!(0b111 << 24) | (2 << 24));
    full.fuses[MAJOR] = Some(!0b11 | 1);
    assert_eq!(full.check().0, Reader::as_sold().check().0);
    assert_eq!(full.revisions(), Reader::as_sold().revisions());
}
