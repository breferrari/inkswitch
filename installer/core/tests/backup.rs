//! A backup and its description.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use inkswitch_core::backup::{BackupFault, Description, Hashes};
use inkswitch_core::{inside, Inkswitch, Layout, Refusal};
use support::{profile, Reader};

fn description() -> Description {
    Description {
        model: "A \"model\"\nof = 'two' lines".to_owned(),
        chip: "chip".to_owned(),
        revision: "v0.2".to_owned(),
        mac: "02:00:00:00:00:01".to_owned(),
        date: "2026-12-28".to_owned(),
        esptool: "5.7.0".to_owned(),
        hashes: Hashes::of(b"abc"),
    }
}

#[test]
fn the_hashes_are_the_known_ones() {
    let hashes = Hashes::of(b"abc");
    assert_eq!(hashes.sha256, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    assert_eq!((hashes.md5.as_str(), hashes.bytes), ("900150983cd24fb0d6963f7d28e17f72", 3));
}

#[test]
fn a_description_comes_back_as_it_was() {
    let text = description().to_text();
    assert!(text.starts_with("# Private"));
    assert_eq!(Description::parse(&text), Ok(description()));
}

#[test]
fn a_description_that_is_wrong() {
    let text = Description { model: "one line".to_owned(), ..description() }.to_text();
    assert_eq!(Description::parse(&text.replace("format = 1", "format = 2")), Err(BackupFault::Later));
    for line in text.lines().skip(1) {
        let without = text.replace(&format!("{line}\n"), "");
        assert!(matches!(Description::parse(&without), Err(BackupFault::Description(_))), "without {line}");
    }
    for (from, to) in [("ba7816", "BA7816"), ("ba7816", "a7816"), ("900150", "zz0150"), ("bytes = 3", "bytes = -3")] {
        assert!(text.contains(from));
        assert!(Description::parse(&text.replace(from, to)).is_err(), "{to}");
    }
    assert!(Description::parse("").is_err());
    assert!(Description::parse("\u{0}\u{1}").is_err());
}

#[test]
fn a_file_that_is_another() {
    let compare = |bytes: &[u8]| description().compare(&Hashes::of(bytes));
    assert_eq!(compare(b"abc"), Ok(()));
    assert_eq!(compare(b"abd"), Err(BackupFault::Content));
    assert_eq!(compare(b"ab"), Err(BackupFault::Length(3, 2)));
    assert_eq!(compare(b"abcd"), Err(BackupFault::Length(3, 4)));
}

#[test]
fn what_is_in_a_backup() {
    let profiles = [profile()];
    let chip = profiles[0].chip.clone();
    let sold = inside(&profiles, &chip, Reader::as_sold().flash);
    assert_eq!((sold.layout, sold.inkswitch, sold.slots.len()), (Some(Layout::Shipped), Some(Inkswitch::Absent), 2));
    let installed = inside(&profiles, &chip, Reader::installed().flash);
    assert_eq!((installed.inkswitch, installed.refusals), (Some(Inkswitch::Whole), vec![]));
    assert_eq!(inside(&profiles, &chip, vec![0xFF; 16 << 20]).refusals.len(), 1);
    assert_eq!(inside(&profiles, "another", Reader::as_sold().flash).chip, None);
    assert_eq!(inside(&profiles, &chip, vec![0xFF; 4096]).chip, None);
    assert!(!sold.refusals.contains(&Refusal::FlashUnreadable));
}

/// Files that the page wrote lie on people's computers. A later version still has to read them.
#[test]
fn a_description_that_the_page_made_is_still_read() {
    let text = std::fs::read_to_string(support::repository().join("common/testdata/backup-of-the-page.toml")).unwrap();
    let read = Description::parse(&text).unwrap();
    assert_eq!((read.mac.as_str(), read.esptool.as_str()), ("02:00:00:00:00:ab", "esptool-js 0.8.1"));
    assert_eq!((read.hashes.bytes, read.to_text()), (16_777_216, text));
}
