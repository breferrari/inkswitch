//! The list of writes of an install, on a flash in memory.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use std::fs;

use inkswitch_core::backup::{BackupFault, Description, Hashes};
use inkswitch_core::install::{firmwares, plan, Built, CheckedBackup, InstallRefusal, Part, Plan, Write};
use inkswitch_core::record::{self, Sector};
use inkswitch_core::{inside, table, Inkswitch, Refusal};
use sha2::{Digest, Sha256};
use support::{image, installed_table, profile, repository, Reader};

const FIRST: usize = 0x1_0000;
const SECOND: usize = 0x7F_0000;
const NEW_SECOND: usize = 0x7D_0000;
const OTADATA: usize = 0xE000;

/// An image whose bytes fit its hash, of about `length` bytes.
fn firmware(text: &str, length: usize) -> Vec<u8> {
    let mut out = image(Some("a_library"), text);
    out.truncate(24 + 8);
    let segment = length.next_multiple_of(4).max(256);
    out[28..32].copy_from_slice(&u32::try_from(segment).unwrap().to_le_bytes());
    out.extend(image(Some("a_library"), text)[32..32 + 256].to_vec());
    out.resize(32 + segment, 0x11);
    out.resize(out.len() + 16 - out.len() % 16, 0);
    let hash = Sha256::digest(&out);
    out.extend(hash);
    out
}

fn entry(sequence: u32, state: u32) -> Vec<u8> {
    // CRC-32 with the initial value 0, one bit at a time: not the code under test.
    let mut crc = 0u32;
    for bit in (0..32).map(|i| sequence >> i & 1) {
        crc = if (crc ^ bit) & 1 == 1 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
    }
    let mut out = sequence.to_le_bytes().to_vec();
    out.resize(24, 0xFF);
    out.extend(state.to_le_bytes());
    out.extend((!crc).to_le_bytes());
    out
}

/// A reader as sold, with these images in its slots and these two entries of otadata.
fn sold(slots: [Option<&[u8]>; 2], entries: [Option<(u32, u32)>; 2]) -> Reader {
    let mut reader = Reader::as_sold();
    reader.flash[0x9000..].fill(0xFF);
    reader.flash[0x9000..0xE000].fill(0xA1); // nvs, which has to stay as it is
    reader.flash[0xFD_0000..].fill(0xA2); // littlefs and coredump
    for (at, image) in [FIRST, SECOND].into_iter().zip(slots) {
        reader.put(at, image.unwrap_or_default());
    }
    for (at, e) in [OTADATA, OTADATA + 0x1000].into_iter().zip(entries) {
        reader.put(at, &e.map(|(sequence, state)| entry(sequence, state)).unwrap_or_default());
    }
    reader
}

fn described(flash: &[u8]) -> Description {
    let text = String::new;
    Description {
        model: profile().model,
        chip: profile().chip,
        revision: text(),
        mac: text(),
        date: text(),
        esptool: text(),
        hashes: Hashes::of(flash),
    }
}

fn backup(flash: &[u8]) -> CheckedBackup {
    CheckedBackup::new(&described(flash), flash.to_vec()).unwrap()
}

fn built() -> Built {
    let mut loader = firmware("[x] inkswitch loader: reset", 20_000);
    let mut menu = image(Some("inkswitch_menu"), "");
    for image in [&mut loader, &mut menu] {
        let body = image.len() - 32;
        let hash = Sha256::digest(&image[..body]);
        image[body..].copy_from_slice(&hash);
    }
    Built { loader, menu }
}

fn planned(reader: &Reader, names: &[&str]) -> Result<Plan, InstallRefusal> {
    let names: Vec<String> = names.iter().map(|n| (*n).to_owned()).collect();
    plan(&profile(), &reader.check().0, &backup(&reader.flash), &built(), &names)
}

fn writes(plan: &Plan) -> &[Write] {
    plan.writes("yes").unwrap()
}

fn parts(plan: &Plan) -> Vec<Part> {
    writes(plan).iter().map(|w| w.part).collect()
}

fn after(flash: &[u8], writes: &[Write]) -> Vec<u8> {
    let mut flash = flash.to_vec();
    writes.iter().for_each(|w| w.apply(&mut flash));
    flash
}

/// The slot that otadata names, told as ESP-IDF does.
fn named(flash: &[u8]) -> Option<u32> {
    let word = |at: usize| u32::from_le_bytes(flash[at..at + 4].try_into().unwrap());
    let counts = |at: &usize| {
        let (sequence, state) = (word(*at), word(at + 24));
        sequence != u32::MAX && state != 3 && state != 4 && flash[*at..at + 32] == entry(sequence, state)[..]
    };
    [OTADATA, OTADATA + 0x1000].iter().filter(|at| counts(at)).map(|at| word(*at)).max().map(|s| (s - 1) % 2)
}

const BLANK: [Option<(u32, u32)>; 2] = [None, None];
const UNDEFINED: u32 = u32::MAX;

#[test]
fn the_order_for_each_reader() {
    use Part::{Choice, Firmware, Loader, Menu, Record, Table};
    let (a, b) = (firmware("one", 5000), firmware("two", 9000));
    let (a, b) = (Some(&a[..]), Some(&b[..]));
    let names_first = [Some((1, UNDEFINED)), None];
    let names_second = [Some((7, 2)), Some((8, 2))];
    let cases = [
        ("one, first", [a, None], names_first, vec![Menu, Record, Loader, Table], 0),
        ("one, first, and otadata is empty", [a, None], BLANK, vec![Choice(0), Menu, Record, Loader, Table], 0),
        (
            "one, first, and otadata names the empty slot",
            [a, None],
            names_second,
            vec![Choice(0), Menu, Record, Loader, Table],
            0,
        ),
        ("one, second", [None, b], names_second, vec![Firmware(0), Choice(0), Menu, Record, Loader, Table], 0),
        ("two, the first starts", [a, b], names_first, vec![Firmware(1), Menu, Record, Loader, Table], 0),
        ("two, and otadata is empty", [a, b], BLANK, vec![Choice(0), Firmware(1), Menu, Record, Loader, Table], 0),
        (
            "two, the second starts",
            [a, b],
            names_second,
            vec![Choice(0), Firmware(1), Menu, Record, Loader, Table, Choice(1), Record],
            1,
        ),
    ];
    for (name, slots, entries, order, chosen) in cases {
        let reader = sold(slots, entries);
        let names = &["One", "Two"][..slots.iter().flatten().count()];
        let plan = planned(&reader, names).unwrap();
        assert_eq!((parts(&plan), plan.chosen), (order, chosen), "{name}");
        let flash = after(&reader.flash, writes(&plan));

        assert_eq!(named(&flash), Some(chosen.into()), "{name}");
        let images: Vec<&[u8]> = slots.into_iter().flatten().collect();
        for (at, image) in [FIRST, NEW_SECOND].into_iter().zip(&images) {
            assert_eq!(&flash[at..at + image.len()], *image, "{name}");
        }
        assert_eq!(flash[0x8000..0x8C00], installed_table()[..], "{name}: the table that ESP-IDF's tool makes");
        let report = inside(&[profile()], "ESP32-S3", flash.clone());
        assert_eq!(
            (report.inkswitch, report.refusals, report.notes),
            (Some(Inkswitch::Whole), vec![], vec![]),
            "{name}"
        );

        // The later of the two records agrees with otadata, and has the names.
        let records = [0xFC_E000, 0xFC_F000].map(|at| record::decode(&flash[at..at + 0x1000]));
        let valid = records.into_iter().filter_map(|s| if let Sector::Valid(r) = s { Some(r) } else { None });
        let last = valid.max_by_key(|r| r.sequence).unwrap();
        assert_eq!(last.chosen, chosen, "{name}");
        for ((slot, name), image) in last.slots.iter().zip(names).zip(&images) {
            assert_eq!((slot.name.as_str(), &slot.sha256[..]), (*name, &image[image.len() - 32..]));
        }
        let seen = [OTADATA, OTADATA + 0x1000].map(|at| u32::from_le_bytes(flash[at..at + 4].try_into().unwrap()));
        assert_eq!(last.otadata_seen, seen, "{name}");

        // What is the firmwares' own stays.
        for own in [0x9000..0xE000, 0xFD_0000..0x100_0000] {
            assert_eq!(flash[own.clone()], reader.flash[own], "{name}");
        }
        assert_eq!(plan.originals, reader.flash[..0x9000], "{name}");
    }
}

/// Between any two writes, the slot that otadata names is whole where the table of that moment has it.
#[test]
fn between_two_writes_the_named_firmware_is_whole() {
    let (a, b) = (firmware("one", 5000), firmware("two", 0x30_0000));
    for entries in [[Some((1, UNDEFINED)), None], [Some((2, UNDEFINED)), None], [Some((9, 2)), Some((8, 2))], BLANK] {
        for slots in [[Some(&a[..]), Some(&b[..])], [None, Some(&b[..])], [Some(&a[..]), None]] {
            let reader = sold(slots, entries);
            let plan = planned(&reader, &["One", "Two"][..slots.iter().flatten().count()]).unwrap();
            let all = writes(&plan);
            for n in 1..=all.len() {
                let flash = after(&reader.flash, &all[..n]);
                let table = table::parse(&flash[0x8000..0x8C00], 16 << 20);
                let whole = |slot: u32| {
                    let at = table.find(0, 0x10 + u8::try_from(slot).unwrap()).unwrap().offset as usize;
                    [&a, &b].iter().any(|i| flash[at..].starts_with(i))
                };
                // As shipped, a loader goes on to the other slot if the named one is empty or damaged.
                let shipped = table.find(0, 0).is_none();
                let slot = named(&flash).unwrap_or(0);
                assert!(whole(slot) || (shipped && whole(1 - slot)), "{entries:?}, after {n} of {:?}", parts(&plan));
            }
        }
    }
}

#[test]
fn a_run_after_a_cut_ends_in_the_same_flash() {
    let (a, b) = (firmware("one", 5000), firmware("two", 0x3_0000));
    let cases = [([Some(&a[..]), Some(&b[..])], [None, Some((2, UNDEFINED))]), ([None, Some(&b[..])], BLANK)];
    for (slots, entries) in cases {
        let reader = sold(slots, entries);
        let saved = backup(&reader.flash);
        let plan = planned(&reader, &["One", "Two"][..slots.iter().flatten().count()]).unwrap();
        let all = writes(&plan);
        let end = after(&reader.flash, all);
        assert_eq!(plan.done(&saved, &reader.flash), Some(0));
        assert_eq!(plan.done(&saved, &end), Some(all.len()));
        for n in 0..all.len() {
            let before = after(&reader.flash, &all[..n]);
            for cut in [0, 16, all[n].bytes.len() / 2] {
                let mut flash = before.clone();
                flash[all[n].range()].fill(0xFF);
                let at = all[n].range().start;
                flash[at..at + cut].copy_from_slice(&all[n].bytes[..cut]);
                flash[0x9000..0x9100].fill(0); // a firmware ran in between, and changed its settings
                let done = plan.done(&saved, &flash).unwrap();
                // Half of a sector may be all that there is to write in it.
                let whole = flash[all[n].range()] == all[n].bytes[..];
                assert!(done == n + usize::from(whole), "{done} and not {n}, cut at {cut}");
                let mut again = after(&flash, &all[done..]);
                again[0x9000..0x9100].fill(0xA1);
                assert!(again == end, "cut in write {n} at {cut}");
            }
        }
        let mut other = after(&reader.flash, &all[..2]);
        other[0x20_0000] ^= 1;
        assert_eq!(plan.done(&saved, &other), None, "somebody else wrote to it");
    }
}

#[test]
fn nothing_without_a_yes() {
    let a = firmware("one", 5000);
    let plan = planned(&sold([Some(&a), None], BLANK), &["One"]).unwrap();
    for typed in ["", "no", "y", "yes please", "yess"] {
        assert_eq!(plan.writes(typed), None, "{typed:?}");
    }
    assert!(plan.writes(" Yes\n").is_some());
}

#[test]
fn a_backup_that_was_changed_is_none() {
    let reader = sold([None, None], BLANK);
    let mut changed = reader.flash.clone();
    changed[0x9000] ^= 1;
    assert!(matches!(CheckedBackup::new(&described(&reader.flash), changed), Err(BackupFault::Content)));
}

#[test]
fn what_is_refused() {
    let (a, b) = (firmware("one", 5000), firmware("two", 9000));
    let both = || sold([Some(&a), Some(&b)], [Some((1, UNDEFINED)), None]);
    let names = ["One", "Two"];
    let refused = |reader: &Reader, names: &[&str]| planned(reader, names).unwrap_err();

    let mut locked = both();
    locked.fuses[0] = None;
    assert_eq!(refused(&locked, &names), InstallRefusal::Checked);
    let mut no_table = both();
    no_table.flash[0x8000..0x9000].fill(0xFF);
    assert_eq!(refused(&no_table, &names), InstallRefusal::Checked);

    for part in [1, 4, 5] {
        // After the moved firmware, the loader, and the table: a backup made then is not one to install from.
        let plan = planned(&both(), &names).unwrap();
        let mut reader = both();
        reader.flash = after(&reader.flash, &writes(&plan)[..part]);
        assert_eq!(refused(&reader, &names), InstallRefusal::BackupHasInkswitch, "after {part}");
    }

    // Cut while the second firmware moves: neither the loader nor the table is ours yet, and its old place is damaged.
    let large = firmware("two", 0x30_0000);
    let mut reader = sold([Some(&a), Some(&large)], [Some((1, UNDEFINED)), None]);
    let half = 0x25_0000;
    reader.flash[NEW_SECOND..NEW_SECOND + half].copy_from_slice(&large[..half]);
    assert_eq!(refused(&reader, &["One"]), InstallRefusal::BackupHasInkswitch);

    let mut no_loader = both();
    no_loader.flash[..0x8000].fill(0xFF);
    assert_eq!(refused(&no_loader, &names), InstallRefusal::NoLoader);
    assert_eq!(refused(&sold([None, None], BLANK), &[]), InstallRefusal::NoFirmware);
    let long = firmware("long", 0x7C_0000);
    assert_eq!(refused(&sold([Some(&long), None], BLANK), &["Long"]), InstallRefusal::TooLong(0));
    assert_eq!(refused(&sold([None, Some(&long)], BLANK), &["Long"]), InstallRefusal::TooLong(1));
    for state in [0, 1] {
        let trial = sold([Some(&a), Some(&b)], [Some((1, 2)), Some((2, state))]);
        assert_eq!(refused(&trial, &names), InstallRefusal::OnTrial(1));
    }
    let undone = sold([Some(&a), Some(&b)], [Some((1, 2)), Some((2, 4))]);
    assert_eq!(planned(&undone, &names).unwrap().chosen, 0, "an update that was undone does not count");

    assert_eq!(refused(&both(), &["One"]), InstallRefusal::NameCount(2));
    for bad in ["", "a name that is longer than the 32 bytes", "Ünicode", "two\nlines", " a space"] {
        assert_eq!(refused(&both(), &["One", bad]), InstallRefusal::Name(bad.to_owned()));
    }

    let reader = both();
    let with = |built: &Built| {
        plan(&profile(), &reader.check().0, &backup(&reader.flash), built, &names.map(str::to_owned)).unwrap_err()
    };
    let (mut loader, mut menu) = (built(), built());
    loader.loader[200] ^= 1;
    menu.menu = a.clone();
    assert_eq!(with(&loader), InstallRefusal::Built(Part::Loader));
    assert_eq!(with(&menu), InstallRefusal::Built(Part::Menu));
    let mut other = described(&reader.flash);
    other.model = "Another reader".to_owned();
    let other = CheckedBackup::new(&other, reader.flash.clone()).unwrap();
    let names = names.map(str::to_owned);
    assert_eq!(plan(&profile(), &reader.check().0, &other, &built(), &names).unwrap_err(), InstallRefusal::OtherModel);
    assert!(!reader.check().0.refusals.contains(&Refusal::NoAnswer));
}

#[test]
fn a_firmware_that_is_damaged_is_named_and_not_kept() {
    let (a, mut b) = (firmware("one", 5000), firmware("two", 9000));
    b[3000] ^= 1;
    let plan = planned(&sold([Some(&a), Some(&b)], [None, Some((2, UNDEFINED))]), &["One"]).unwrap();
    assert_eq!((plan.kept.len(), plan.broken.clone(), plan.chosen), (1, vec![1], 0));
}

#[test]
fn the_record_is_written_as_the_test_data_has_it() {
    let bytes = fs::read(repository().join("common/testdata/record-v1.bin")).unwrap();
    let Sector::Valid(record) = record::decode(&bytes) else { panic!("not read") };
    assert_eq!(record::encode(&record).unwrap(), bytes);
}

#[test]
fn what_is_compared_is_what_install_touches() {
    let (a, b) = (firmware("one", 5000), firmware("two", 9000));
    let plan = planned(&sold([Some(&a), Some(&b)], [None, Some((2, UNDEFINED))]), &["One", "Two"]).unwrap();
    let ranges: Vec<_> = plan.compared().iter().map(|r| (r.offset(), r.length())).collect();
    assert_eq!(ranges, [(0, 0x9000), (0xE000, 0x2000), (0x1_0000, 0x7E_0000), (0x7F_0000, 0x7E_0000)]);
    for write in writes(&plan) {
        let (from, to) = (write.range().start, write.range().end);
        assert!(
            ranges.iter().any(|(at, size)| from >= *at as usize && to <= (at + size) as usize) || from == NEW_SECOND
        );
    }
    assert_eq!((plan.first.offset, &plan.first.bytes[..a.len()]), (0x1_0000, &a[..]));
}

/// A table that would put the menu app over a firmware's own partition gives no list.
#[test]
fn no_write_touches_what_is_the_firmwares_own() {
    let a = firmware("one", 5000);
    let reader = sold([Some(&a), None], BLANK);
    let (toml, csv) = support::profile_texts();
    for (from, to) in [("0xF90000", "0xFD0000"), ("0xFCE000", "0xFCF000"), ("0xF90000", "0xFF0000")] {
        let wrong = inkswitch_core::Profile::parse(&toml, &csv.replace(from, to)).unwrap();
        let names = ["One".to_owned()];
        let got = plan(&wrong, &reader.check().0, &backup(&reader.flash), &built(), &names);
        assert_eq!(got.unwrap_err(), InstallRefusal::Profile, "{from} at {to}");
    }
}

#[test]
fn the_settings_in_the_loaders_header() {
    let a = firmware("one", 5000);
    let sealed = |mut image: Vec<u8>| {
        let body = image.len() - 32;
        let hash = Sha256::digest(&image[..body]);
        image[body..].copy_from_slice(&hash);
        image
    };
    let mut reader = sold([Some(&a), None], BLANK);
    assert_eq!(planned(&reader, &["One"]).unwrap().settings, None);
    reader.flash[2] = 0;
    reader.flash[3] = 0x40;
    let (shipped, ours) = planned(&reader, &["One"]).unwrap().settings.unwrap();
    assert_eq!((shipped.to_string(), ours.to_string()), ("QIO, 40 MHz, 16 MB".into(), "DIO, 80 MHz, 16 MB".into()));

    let mut small = built();
    small.loader[3] = 0x3F;
    small.loader = sealed(small.loader);
    let got = plan(&profile(), &reader.check().0, &backup(&reader.flash), &small, &["One".to_owned()]);
    assert_eq!(got.unwrap_err(), InstallRefusal::Built(Part::Loader), "8 MB is less than the table needs");
}

#[test]
fn a_name_is_suggested_and_never_a_librarys() {
    let rules = "# a comment\nlibrary \"a_library\"\nversion \"Reader One\" \"One version: \"\n";
    let mut named = firmware("x", 5000);
    named[32 + 48..32 + 57].copy_from_slice(b"hapaperx1");
    let body = named.len() - 32;
    let hash = Sha256::digest(&named[..body]);
    named[body..].copy_from_slice(&hash);
    let (marked, plain) = (firmware("One version: 2.1", 5000), firmware("nothing", 5000));
    for (image, want) in [(&named, Some("hapaperx1")), (&marked, Some("Reader One")), (&plain, None)] {
        let reader = sold([None, Some(image)], BLANK);
        let found = firmwares(&profile(), &reader.check().0, &backup(&reader.flash), rules).unwrap();
        assert_eq!(found, [(1, want.map(str::to_owned))]);
    }
}
