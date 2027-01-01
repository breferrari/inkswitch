//! The list of writes of a removal, on a flash in memory.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use inkswitch_core::install;
use inkswitch_core::remove::{fits, originals, plan, Held, Removal, RemoveRefusal};
use inkswitch_core::steps::{Part, Write};
use inkswitch_core::{inside, Inkswitch, Layout, Refusal};
use support::made::{
    after, backup, built, entry, firmware, images, installed, named, FIRST, NEW_SECOND, OTADATA, SECOND,
};
use support::{profile, Reader};

const UNDEFINED: u32 = u32::MAX;
const RECORD: usize = 0xFC_E000;
const TABLE: usize = 0x8000;

fn removal(sold: &[u8], now: &[u8], keep: u8) -> Result<Removal, RemoveRefusal> {
    plan(&profile(), &backup(now), &backup(sold), keep, "")
}

fn writes(removal: &Removal) -> &[Write] {
    removal.steps.writes("yes").unwrap()
}

fn held(slot: u8, name: &str) -> Held {
    Held { slot, name: Some(name.to_owned()) }
}

#[test]
fn the_order_for_each_slot() {
    use Part::{Choice, Firmware, Loader, Old, Record, Rest, Table};
    let end = [Old, Old, Table, Loader, Rest];
    let copy = [Firmware(0), Choice(0), Record];
    let cases = [
        (0, 0, end.to_vec()),
        (0, 1, [&[Choice(0), Record], &end[..]].concat()),
        (1, 0, [&[Choice(1), Record], &copy[..], &end[..]].concat()),
        (1, 1, [&copy[..], &end[..]].concat()),
    ];
    for (keep, chosen, order) in cases {
        let (sold, now) = installed([true, true], chosen);
        let removal = removal(&sold, &now, keep).unwrap();
        let parts: Vec<Part> = writes(&removal).iter().map(|w| w.part).collect();
        assert_eq!(parts, order, "keep {keep}, chosen {chosen}");
        let (one, two) = (held(0, "One"), held(1, "Two"));
        let (stays, goes) = if keep == 0 { (one, two) } else { (two, one) };
        assert_eq!((&removal.stays, &removal.goes, removal.named), (&stays, &Some(goes), true));

        let flash = after(&now, writes(&removal));
        assert!(flash[..0x9000] == sold[..0x9000], "the originals are not back");
        let image = &images()[usize::from(keep)];
        assert!(flash[FIRST..].starts_with(image) && named(&flash) == Some(0));
        for own in [0x9000..OTADATA, 0xFD_0000..0x100_0000] {
            assert!(flash[own.clone()] == now[own], "what is the firmwares' own was touched");
        }
        assert!(flash[0xF5_0000..0xFD_0000].iter().all(|b| *b == 0xFF), "a part of inkswitch is still there");

        // The reader is one that inkswitch was never on, and it can be installed again.
        let report = inside(&[profile()], "ESP32-S3", flash.clone());
        assert_eq!((report.inkswitch.clone(), &report.refusals), (Some(Inkswitch::Absent), &vec![]));
        assert_eq!(report.slots[1].content, inkswitch_core::image::Content::None);
        install::plan(&profile(), &report, &backup(&flash), &built(), &["Again".to_owned()], "").unwrap();
    }
}

#[test]
fn one_firmware_alone() {
    let (sold, now) = installed([true, false], 0);
    let got = removal(&sold, &now, 0).unwrap();
    assert_eq!((got.stays, got.goes), (held(0, "One"), None));
    assert_eq!(removal(&sold, &now, 1), Err(RemoveRefusal::NotWhole(1)));
}

/// After each write, and after each cut inside one that is not the loader or the table, the slot that otadata names holds
/// a whole firmware.
#[test]
fn a_firmware_starts_after_each_cut() {
    for (keep, chosen) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
        let (sold, now) = installed([true, true], chosen);
        let removal = removal(&sold, &now, keep).unwrap();
        let starts = |flash: &[u8], what: &str| {
            let at = if flash[TABLE..0x9000] == now[TABLE..0x9000] { NEW_SECOND } else { SECOND };
            let at = [FIRST, at][named(flash).expect("otadata names no slot") as usize];
            let whole = images().iter().any(|i| flash[at..].starts_with(i));
            assert!(whole, "keep {keep}, chosen {chosen}, {what}: nothing starts");
        };
        let mut flash = now.clone();
        for write in writes(&removal) {
            if let Some(needs) = &write.needs {
                assert!(flash[needs.offset as usize..].starts_with(&needs.bytes), "{:?}", write.part);
            }
            if !matches!(write.part, Part::Loader | Part::Table) {
                for part in [0, 16, 4096, write.bytes.len() / 2] {
                    let mut cut = flash.clone();
                    let range = write.range();
                    cut[range.clone()].fill(0xFF);
                    let part = part.min(range.len());
                    cut[range.start..range.start + part].copy_from_slice(&write.bytes[..part]);
                    starts(&cut, &format!("{:?} cut at {part}", write.part));
                }
            }
            write.apply(&mut flash);
            starts(&flash, &format!("{:?} done", write.part));
        }
    }
}

#[test]
fn a_run_goes_on_where_the_last_one_was_cut() {
    for (keep, chosen) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
        let (sold, now) = installed([true, true], chosen);
        let removal = removal(&sold, &now, keep).unwrap();
        let all = writes(&removal);
        let end = after(&now, all);
        for i in 0..all.len() {
            for middle in [false, true] {
                let mut flash = after(&now, &all[..i]);
                if middle {
                    let range = all[i].range();
                    flash[range.start..range.start + range.len() / 2].fill(0x5A);
                }
                // The menu may have opened since, and written its record.
                if !matches!(all[i].part, Part::Rest) {
                    flash[RECORD + 20] ^= 1;
                }
                let begin = removal.steps.done(backup(&now).before(), &flash).expect("not found");
                assert!(begin < all.len(), "{:?}", all[i].part);
                let got = after(&flash, &all[begin..]);
                assert!(got == end, "keep {keep}, chosen {chosen}, {:?}, middle {middle}: from {begin}", all[i].part);
            }
        }
        assert_eq!(removal.steps.done(backup(&now).before(), &end), Some(all.len()));
        // The owner chose the other firmware in the middle. A run goes on only where that is written over anyway.
        for sector in [OTADATA, OTADATA + 0x1000] {
            let mut other = after(&now, &all[..all.len() - 5]);
            other[sector..sector + 32].copy_from_slice(&entry(90, UNDEFINED));
            if let Some(begin) = removal.steps.done(backup(&now).before(), &other) {
                assert!(after(&other, &all[begin..]) == end, "keep {keep}, chosen {chosen}: from {begin}");
            }
        }
        // Somebody else wrote to a slot.
        let mut other = now.clone();
        other[FIRST + 100] ^= 1;
        other[NEW_SECOND + 100] ^= 1;
        assert_eq!(removal.steps.done(backup(&now).before(), &other), None);
    }
}

#[test]
fn a_record_that_cannot_be_read_does_not_stop_it() {
    let (sold, mut now) = installed([true, true], 1);
    now[RECORD..RECORD + 0x2000].fill(0x5A);
    let got = removal(&sold, &now, 1).unwrap();
    assert!(!got.named && writes(&got).iter().all(|w| w.part != Part::Record));
    assert!(after(&now, writes(&got))[RECORD..RECORD + 0x2000].iter().all(|b| *b == 0xFF));
    assert_ne!(got.stays.name.as_deref(), Some("Two"));
}

/// An update came into the slot after the menu opened last: the name in the record is that of another image.
#[test]
fn a_name_counts_for_its_own_image() {
    let (sold, mut now) = installed([true, true], 0);
    let update = firmware("three", 9000);
    now[NEW_SECOND..NEW_SECOND + update.len()].copy_from_slice(&update);
    let got = removal(&sold, &now, 0).unwrap();
    assert_eq!(got.stays, held(0, "One"));
    assert_ne!(got.goes.unwrap().name.as_deref(), Some("Two"));
}

#[test]
fn every_refusal() {
    let (sold, now) = installed([true, true], 0);
    assert!(removal(&sold, &now, 0).unwrap().steps.writes("no").is_none());
    let mut trial = now.clone();
    trial[OTADATA + 0x1000..OTADATA + 0x1020].copy_from_slice(&entry(90, 1));
    assert_eq!(removal(&sold, &trial, 0), Err(RemoveRefusal::OnTrial(1)));
    let mut broken = now.clone();
    broken[NEW_SECOND + 5000] ^= 1;
    assert_eq!(removal(&sold, &broken, 1), Err(RemoveRefusal::NotWhole(1)));
    assert!(removal(&sold, &broken, 0).is_ok(), "what goes need not be whole");
    assert_eq!(removal(&sold, &sold, 0), Err(RemoveRefusal::NoInkswitch));

    // The originals: inkswitch's own, too short, without a loader, or with a damaged table.
    assert_eq!(removal(&now, &now, 0), Err(RemoveRefusal::Originals));
    let mut ours = sold.clone();
    ours[..TABLE].copy_from_slice(&now[..TABLE]);
    let mut empty = sold.clone();
    empty[..TABLE].fill(0xFF);
    let mut table = sold.clone();
    table[TABLE + 4] ^= 1;
    for wrong in [&ours[..], &empty, &table, &sold[..TABLE], &[]] {
        assert_eq!(removal(wrong, &now, 0), Err(RemoveRefusal::Originals));
    }
    let alone = backup(&sold[..0x9000]);
    assert!(originals(&profile(), &alone).unwrap() == &sold[..0x9000]);
}

/// A first run wants inkswitch's table. One that goes on takes any, because a cut may have left it like that.
#[test]
fn the_reader_that_it_may_begin_on() {
    let mut damaged = Reader::installed();
    damaged.put(TABLE, &[0; 0x1000]);
    let mut locked = Reader::installed();
    locked.security.as_mut().unwrap().flags = 1;
    let sold = Reader::as_sold();
    assert_eq!(fits(&Reader::installed().check().0, false), Ok(()));
    assert_eq!(fits(&sold.check().0, false), Err(RemoveRefusal::NoInkswitch));
    assert_eq!(sold.check().0.layout, Some(Layout::Shipped));
    assert!(matches!(fits(&damaged.check().0, false), Err(RemoveRefusal::Reader(_))));
    for reader in [&damaged, &sold] {
        assert_eq!(fits(&reader.check().0, true), Ok(()));
    }
    let Err(RemoveRefusal::Reader(why)) = fits(&locked.check().0, true) else { panic!("a lock is let through") };
    assert!(why.iter().all(|r| matches!(r, Refusal::Locked(_))));
}
