//! Whether a backup may be written back to a reader.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use inkswitch_core::backup::{Description, Hashes};
use inkswitch_core::image::Content;
use inkswitch_core::restore::{between, range, RestoreRefusal};
use inkswitch_core::{FlashRange, Refusal, Report, SecurityInfo};
use support::{earlier_table, profile, shipped_table, Reader};

const FLASH: u32 = 16 << 20;

fn description() -> Description {
    let text = String::new;
    Description {
        model: profile().model,
        chip: profile().chip,
        revision: text(),
        mac: text(),
        date: text(),
        esptool: text(),
        hashes: Hashes { bytes: u64::from(FLASH), sha256: text(), md5: text() },
    }
}

fn asked(reader: &Reader, description: &Description) -> Result<FlashRange, RestoreRefusal> {
    range(&reader.check().0, FlashRange::new(0, FLASH, FLASH), description)
}

/// What restore is for: a reader whose start was damaged.
#[test]
fn a_damaged_start_is_no_reason_to_refuse() {
    let mut cases = vec![Reader::as_sold(), Reader::installed()];
    let mut other = profile();
    "other".clone_into(&mut other.shipped[0].0);
    // Empty, damaged, with a wrong check value, and one that no profile has.
    for bytes in
        [vec![0xFF; 0x1000], vec![0; 0x1000], b"\xaa\x50\x01\x07".to_vec(), shipped_table(&other), earlier_table()]
    {
        let mut damaged = Reader::installed();
        damaged.put(0x8000, &bytes);
        assert!(!damaged.check().0.refusals.is_empty(), "the table is not damaged");
        cases.push(damaged);
    }
    let mut empty = Reader::as_sold();
    empty.flash.fill(0xFF);
    cases.push(empty);
    for reader in cases {
        let got = asked(&reader, &description()).unwrap();
        assert_eq!((got.offset(), got.length()), (0, FLASH));
    }
}

/// A whole write onto a chip with encryption on would be the end of it.
#[test]
fn a_locked_reader_is_refused() {
    for (flags, crypt_count) in [(1, 0), (4, 0), (0, 1)] {
        let mut reader = Reader::as_sold();
        reader.security = Some(SecurityInfo { flags, crypt_count, chip_id: 9 });
        let Err(RestoreRefusal::Reader(why)) = asked(&reader, &description()) else { panic!("{flags} {crypt_count}") };
        assert!(why.iter().all(|r| matches!(r, Refusal::Locked(_))) && !why.is_empty(), "{why:?}");
    }
    // The table's fault does not hide a lock.
    let mut reader = Reader::as_sold();
    reader.put(0x8000, &[0; 0x1000]);
    reader.security = Some(SecurityInfo { flags: 0, crypt_count: 1, chip_id: 9 });
    assert!(matches!(asked(&reader, &description()), Err(RestoreRefusal::Reader(_))));
}

#[test]
fn a_reader_that_cannot_be_told_is_refused() {
    let with = |change: fn(&mut Reader)| {
        let mut reader = Reader::as_sold();
        change(&mut reader);
        asked(&reader, &description())
    };
    for change in [
        (|r| r.security = None) as fn(&mut Reader),
        |r| r.flash_id = None,
        |r| r.fuses[1] = None,
        |r| r.readable = 0,
        |r| r.security = Some(SecurityInfo { flags: 0, crypt_count: 0, chip_id: 77 }),
    ] {
        assert!(matches!(with(change), Err(RestoreRefusal::Reader(_))));
    }
    let report = Reader::as_sold().check().0;
    assert_eq!(range(&report, None, &description()), Err(RestoreRefusal::Length));
}

#[test]
fn a_backup_of_another_kind_is_refused() {
    for chip in ["", "esp32"] {
        let other = Description { chip: chip.to_owned(), ..description() };
        assert_eq!(asked(&Reader::as_sold(), &other), Err(RestoreRefusal::Chip));
    }
    let short = Hashes { bytes: u64::from(FLASH) / 2, ..description().hashes };
    let other = Description { hashes: short, ..description() };
    assert_eq!(asked(&Reader::as_sold(), &other), Err(RestoreRefusal::Length));
}

/// A backup may go to another reader only if the two are of one kind, whatever the owner allows.
#[test]
fn between_two_readers() {
    type Change = fn(&mut Description, &mut Report);
    let named = |mac: &str| Description { mac: mac.to_owned(), revision: "v0.2".to_owned(), ..description() };
    let cases: [(Change, Result<(), RestoreRefusal>); 8] = [
        (|_, _| (), Ok(())),
        (|d, _| "one".clone_into(&mut d.mac), Err(RestoreRefusal::OneReader)),
        (|d, _| "esp32".clone_into(&mut d.chip), Err(RestoreRefusal::Chip)),
        (|d, _| d.hashes.bytes /= 2, Err(RestoreRefusal::Length)),
        (|_, r| r.model = Some("another".to_owned()), Err(RestoreRefusal::Model)),
        (|_, r| r.model = None, Err(RestoreRefusal::UnknownModel)),
        // Two units may differ in it. The firmwares say which ones they are for.
        (|d, _| "v0.1".clone_into(&mut d.revision), Ok(())),
        // Words of the file, which anybody can change. What is inside the flash decides.
        (|d, _| "another".clone_into(&mut d.model), Ok(())),
    ];
    for (change, want) in cases {
        let (one, holds) = (named("one"), Reader::as_sold().check().0);
        let (mut other, mut other_holds) = (named("other"), Reader::installed().check().0);
        change(&mut other, &mut other_holds);
        assert_eq!(between((&one, &holds), (&other, &other_holds)), want);
        assert_eq!(between((&other, &other_holds), (&one, &holds)), want);
    }
    let nothing = Report::default();
    assert_eq!(between((&named("one"), &nothing), (&named("other"), &nothing)), Err(RestoreRefusal::UnknownModel));
}

/// Only the firmwares that are written count, and the chip that they are written to.
#[test]
fn a_firmware_for_other_revisions() {
    let named = |mac: &str, revision: &str| {
        let (mac, revision) = (mac.to_owned(), revision.to_owned());
        Description { mac, revision, ..description() }
    };
    let own_holds = Reader::as_sold().check().0;
    for (revisions, is, fits) in [
        ([Some(2), Some(99)], "v0.2", true),
        ([Some(3), None], "v0.2", false),
        ([None, Some(1)], "v0.2", false),
        ([Some(1), None], "", false),
    ] {
        let mut holds = Reader::as_sold().check().0;
        let image = holds.slots.iter_mut().find_map(|s| match &mut s.content {
            Content::Image(image) => Some(image),
            _ => None,
        });
        image.unwrap().revisions = revisions;
        let (from, to) = (named("one", "v9.9"), named("other", is));
        let want = if fits { Ok(()) } else { Err(RestoreRefusal::Revision) };
        assert_eq!(between((&from, &holds), (&to, &own_holds)), want, "{revisions:?} {is}");
        assert_eq!(between((&to, &own_holds), (&from, &holds)), Ok(()));
    }
}
