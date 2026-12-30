//! Which firmwares are whole, on the cases that tests/emulator/run.py gives to the real loader.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use inkswitch_core::add::{self, AddRefusal, Released};
use inkswitch_core::install::{self, InstallRefusal};
use inkswitch_core::remove::{self, RemoveRefusal};
use support::made::{backup, built, firmware, installed, seal, sold, NEW_SECOND};
use support::{cases, profile, value, Reader};

/// Both slots of the installed table are this long.
const SLOT: usize = 0x7A_0000;

/// An image as the case has it.
fn made(lines: &[String]) -> Vec<u8> {
    let is = |key: &str, what: &str| value(lines, key).unwrap() == what;
    let mut image = firmware("one", 9000);
    if is("length", "slot") {
        // The checksum's block is the last four bytes. The hash is not in the slot.
        let segment = SLOT - 4 - 32;
        image.truncate(image.len() - 48);
        image.resize(32 + segment, 0xFF);
        image[28..32].copy_from_slice(&u32::try_from(segment).unwrap().to_le_bytes());
        image.resize(SLOT + 32, 0);
    }
    image[12] = value(lines, "chip").unwrap().parse().unwrap();
    image[23] = value(lines, "hash-byte").unwrap().parse().unwrap();
    seal(&mut image);
    let body = image.len() - 32;
    if is("checksum", "wrong") {
        let mut wrong = image[..body].to_vec();
        wrong[body - 1] ^= 1;
        image[..body].copy_from_slice(&wrong);
        image[body..].copy_from_slice(&<sha2::Sha256 as sha2::Digest>::digest(&wrong));
    }
    if is("hash", "wrong") {
        image[body] ^= 1;
    }
    if is("hash", "none") {
        image.truncate(body);
    }
    image
}

#[test]
fn whole_is_what_the_loader_starts() {
    let cases = cases("whole.txt");
    assert!(cases.len() >= 10);
    let (before, base) = installed([true, true], 0);
    let new = Released::new(&profile(), Reader::as_sold().revisions(), &firmware("three", 9000)).unwrap();
    for (name, lines) in &cases {
        let starts = match value(lines, "starts") {
            Some("yes") => true,
            Some("no") => false,
            other => panic!("{name}: {other:?}"),
        };
        let image = made(lines);
        let mut now = base.clone();
        now[NEW_SECOND..NEW_SECOND + SLOT].fill(0xFF);
        now[NEW_SECOND..NEW_SECOND + image.len()].copy_from_slice(&image);

        let got = add::plan(&profile(), &backup(&now), &new, "Three", Some(0), "").map(|a| a.stays.slot);
        assert_eq!(got, if starts { Ok(1) } else { Err(AddRefusal::OtherNotWhole(1)) }, "{name}: add");

        let got = remove::plan(&profile(), &backup(&now), &backup(&before), 1, "").map(|_| ());
        assert_eq!(got, if starts { Ok(()) } else { Err(RemoveRefusal::NotWhole(1)) }, "{name}: remove");

        let reader = sold([Some(&image), None], [Some((3, u32::MAX)), None]);
        let names = ["One".to_owned()];
        let got =
            install::plan(&profile(), &reader.check().0, &backup(&reader.flash), &built(), &names, "").map(|_| ());
        assert_eq!(got, if starts { Ok(()) } else { Err(InstallRefusal::NoFirmware) }, "{name}: install");
    }
}
