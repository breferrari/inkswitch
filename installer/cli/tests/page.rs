//! The page and the command line look at the same readers and find the same. The page gets the chip's own bytes, and the
//! command line the words of esptool.
#![cfg(unix)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod bench;
#[path = "../../core/tests/support/mod.rs"]
mod support;

use std::fs;

use bench::{has, port, Bench};
use inkswitch::End;
use inkswitch_core::backup::{Description, Hashes};
use inkswitch_core::crc32;
use inkswitch_web::{Backup, Check, Found, Lists, Question};
use support::made::{firmware, sold};
use support::{earlier_table, repository, table, Reader, FUSES};

fn made(mut reader: Reader, change: impl Fn(&mut Reader)) -> Reader {
    // The revision that the stand-in for esptool names, v0.2, is in the lower part of this word.
    reader.fuses[6] = Some(2 << 24 | 2 << 18);
    change(&mut reader);
    reader
}

/// Where a chip has the address of the reader. Only a backup asks there.
const ADDRESS: [u32; 2] = [0x6000_7044, 0x6000_7048];

/// What a chip sends for a question.
fn sent(reader: &Reader, asked: &Question) -> Option<Vec<u8>> {
    let from = asked.offset as usize;
    match asked.kind.as_str() {
        "security" => {
            let info = reader.security?;
            let mut all = info.flags.to_le_bytes().to_vec();
            all.extend([info.crypt_count, 0, 0, 0, 0, 0, 0, 12]);
            all.extend(info.chip_id.to_le_bytes());
            all.extend([0; 4]);
            Some(all)
        }
        "flash-id" => reader.flash_id.as_ref().map(|id| {
            let [high, low] = id.device.to_be_bytes();
            vec![id.manufacturer, high, low]
        }),
        // Made up.
        "word" if asked.offset == ADDRESS[0] => Some(0xAB_u32.to_le_bytes().to_vec()),
        "word" if asked.offset == ADDRESS[1] => Some(0x0200_u32.to_le_bytes().to_vec()),
        "word" => {
            let word = FUSES.iter().position(|f| *f == asked.offset).map_or(Some(0), |i| reader.fuses[i]);
            word.map(|w| w.to_le_bytes().to_vec())
        }
        "flash" => {
            let to = from + asked.length as usize;
            assert!(to <= 0x9000 || from >= 0xE000, "it asks for the owner's settings");
            (to <= reader.readable).then(|| reader.flash[from..to].to_vec())
        }
        other => panic!("{other}"),
    }
}

fn looked(reader: &Reader) -> Found {
    let model = inkswitch_web::models().unwrap().into_iter().find(|m| m.works).unwrap();
    let mut check = Check::new(&model.brand, &model.name).unwrap();
    let mut asked = Vec::new();
    while let Some(question) = check.next() {
        assert!(check.found().is_none() && !asked.contains(&question), "{question:?}");
        assert_eq!(check.next(), Some(question.clone()), "the same one until it is answered");
        assert!(!ADDRESS.contains(&question.offset), "it asks for the reader's address");
        check.answer(sent(reader, &question));
        asked.push(question);
    }
    assert_eq!(asked[0].kind, "security");
    check.found().unwrap()
}

/// By the public layout of the BOOX Picco, as another project read it from a retail unit:
/// crosspoint-reader/crosspoint-reader, `partitions_picco.csv` at a4db019d43844f9bebd004af3215972273d163a8.
fn table_of_a_picco() -> Vec<u8> {
    table(&[
        (1, 2, 0x9000, 0xC000, "nvs"),
        (1, 0, 0x1_5000, 0x2000, "otadata"),
        (0, 0, 0x2_0000, 0xC_0000, "safeboot"),
        (0, 0x10, 0xE_0000, 0xE7_0000, "app"),
        (1, 0x82, 0xF5_0000, 0x8_0000, "spiffs"),
        (1, 3, 0xFD_0000, 0x1_0000, "coredump"),
    ])
}

fn later_record() -> Vec<u8> {
    let mut record = fs::read(repository().join("common/testdata/record-v1.bin")).unwrap();
    record[4] = 2;
    let crc = crc32(&record[..248]).to_le_bytes();
    record[248..].copy_from_slice(&crc);
    record
}

#[test]
fn both_find_the_same_on_the_same_reader() {
    let lock = |i: usize, bit: u32| move |r: &mut Reader| r.fuses[i] = Some(1 << bit);
    let cases = [
        ("as it is sold", made(Reader::as_sold(), |_| {}), None, "absent"),
        ("with inkswitch", made(Reader::installed(), |_| {}), None, "whole"),
        (
            "without a menu app",
            made(Reader::installed(), |r| r.flash[0xF5_0000..0xF5_1000].fill(0xFF)),
            None,
            "partial",
        ),
        ("fuses that are write-protected", made(Reader::as_sold(), |r| r.fuses[0] = Some(4)), None, "absent"),
        ("secure boot", made(Reader::as_sold(), lock(2, 20)), Some("locked"), "absent"),
        ("no download over USB", made(Reader::as_sold(), lock(3, 4)), Some("locked"), "absent"),
        (
            "a flag of the ROM",
            made(Reader::as_sold(), |r| r.security.as_mut().unwrap().flags = 1),
            Some("locked"),
            "absent",
        ),
        ("a later record", made(Reader::installed(), |r| r.put(0xFC_E000, &later_record())), Some("newer"), "whole"),
        ("another build's table", made(Reader::installed(), |r| r.put(0x8000, &earlier_table())), Some("newer"), ""),
        (
            "a table of another model",
            made(Reader::as_sold(), |r| r.put(0x8000, &table_of_a_picco())),
            Some("other-reader"),
            "",
        ),
        ("a damaged table", made(Reader::as_sold(), |r| r.flash[0x8004] ^= 1), Some("damaged"), ""),
        ("no table", made(Reader::as_sold(), |r| r.flash[0x8000..0x9000].fill(0xFF)), Some("damaged"), ""),
    ];
    for (name, reader, stop, inkswitch) in cases {
        let found = looked(&reader);
        assert_eq!(found.stop.as_deref(), stop, "{name}: {:?}", found.reasons);
        assert_eq!(found.inkswitch.as_deref().unwrap_or_default(), inkswitch, "{name}");
        assert_eq!(found.reasons.is_empty(), stop.is_none(), "{name}");

        let (end, out, _) = Bench::new(&reader).check(&[port("/dev/reader")], &[]);
        for words in found.reasons.iter().chain(&found.notes) {
            has(&out, &[words]);
        }
        // For the command line a later record is a note of `check`, and the commands that write refuse it.
        let refused = stop.is_some() && name != "a later record";
        assert_eq!(end, if refused { End::Refusal } else { End::Success }, "{name}: {out}");
    }
}

#[test]
fn what_cannot_be_read_stops_it() {
    let stop = |change: &dyn Fn(&mut Reader)| looked(&made(Reader::as_sold(), change)).stop;
    assert_eq!(stop(&|r| (r.security, r.flash_id) = (None, None)).as_deref(), Some("no-answer"));
    assert_eq!(stop(&|r| r.security = None).as_deref(), Some("lock-unread"));
    for i in 0..5 {
        assert_eq!(stop(&|r| r.fuses[i] = None).as_deref(), Some("lock-unread"), "{i}");
    }
    assert_eq!(stop(&|r| r.flash_id = None).as_deref(), Some("damaged"));
    assert_eq!(stop(&|r| r.readable = 0).as_deref(), Some("damaged"));
    assert_eq!(stop(&|r| r.security.as_mut().unwrap().chip_id = 5).as_deref(), Some("other-reader"));
    assert_eq!(stop(&|r| r.flash_id.as_mut().unwrap().device = 0x4017).as_deref(), Some("other-reader"));
}

#[test]
fn what_is_in_the_slots_comes_after_the_check() {
    let model = inkswitch_web::models().unwrap().into_iter().find(|m| m.works).unwrap();
    let overview = |reader: &Reader| {
        let mut check = Check::new(&model.brand, &model.name).unwrap();
        check.look_closer();
        while let Some(question) = check.next() {
            assert_eq!(question.slot, None, "nothing long before the check is through");
            assert!(!ADDRESS.contains(&question.offset), "it asks for the reader's address");
            check.answer(sent(reader, &question));
        }
        assert_eq!(check.overview(), None);
        check.look_closer();
        while let Some(question) = check.next() {
            assert!(!ADDRESS.contains(&question.offset), "it asks for the reader's address");
            check.answer(sent(reader, &question));
        }
        check.overview()
    };
    let seen = overview(&made(Reader::installed(), |_| {})).unwrap();
    let slots: Vec<_> = seen.slots.iter().map(|s| (s.holds.as_str(), s.starts, s.sha256.is_some())).collect();
    assert_eq!(slots, [("damaged", false, false), ("nothing", false, false)], "the made image has a header alone");
    assert_eq!(seen.places.len(), 8);
    assert_eq!(overview(&made(Reader::as_sold(), |r| r.fuses[2] = Some(1 << 20))), None, "a locked one");
}

const TOOL: &str = "esptool-js 0.0.0";

fn checked(reader: &Reader) -> Check {
    let model = inkswitch_web::models().unwrap().into_iter().find(|m| m.works).unwrap();
    let mut check = Check::new(&model.brand, &model.name).unwrap();
    while let Some(question) = check.next() {
        check.answer(sent(reader, &question));
    }
    check
}

/// Checked, looked at closer, and compared with lists that did not come.
fn compared(reader: &Reader) -> Check {
    let model = inkswitch_web::models().unwrap().into_iter().find(|m| m.works).unwrap();
    let mut check = checked(reader);
    check.look_closer();
    while let Some(question) = check.next() {
        check.answer(sent(reader, &question));
    }
    assert!(check.backup(TOOL, "2027-01-31").is_none(), "not before it was compared");
    check.compare(&Lists::new(&model.brand, &model.name).unwrap());
    check
}

#[test]
fn a_firmware_that_was_released_for_another_model_stops_the_rules_too() {
    let image = firmware("a firmware", 5000);
    let reader = made(sold([None, Some(&image)], [None, None]), |_| {});
    let model = inkswitch_web::models().unwrap().into_iter().find(|m| m.works).unwrap();
    let mut check = checked(&reader);
    let lists = |digest: &str| {
        let mut lists = Lists::new(&model.brand, &model.name).unwrap();
        let repository = lists.wanted().remove(0);
        lists.came(&repository);
        // A file counts as another model's only beside one for this model. The pattern is from the data.
        let data = fs::read_to_string(support::repository().join("profiles/releases.toml")).unwrap();
        let line = data.lines().skip_while(|l| !l.contains(&repository)).find(|l| l.starts_with("files")).unwrap();
        let ours = line.split('"').nth(3).unwrap().replace('*', "9");
        lists.add(&repository, "9", &ours, 1000.0, &format!("sha256:{}", "a".repeat(64)));
        lists.add(&repository, "9", "other-9.bin", 5000.0, digest);
        lists
    };
    let released = lists(&format!("sha256:{}", Hashes::of(&image).sha256));
    check.compare(&released);
    assert_eq!(check.found().unwrap().stop, None, "nothing is known of the slots yet");
    check.look_closer();
    while let Some(question) = check.next() {
        check.answer(sent(&reader, &question));
    }
    check.compare(&lists(&format!("sha256:{}", "0".repeat(64))));
    assert_eq!(check.found().unwrap().stop, None);
    assert!(check.backup(TOOL, "2027-01-31").is_some());

    check.compare(&released);
    let found = check.found().unwrap();
    assert_eq!(
        (found.stop.as_deref(), found.reasons),
        (
            Some("other-model"),
            vec!["a slot holds the file other-9.bin, which was released for another model".to_owned()]
        )
    );
    assert!(check.backup(TOOL, "2027-01-31").is_none(), "nothing follows on this reader");
}

#[test]
fn the_command_line_takes_the_backup_of_the_page_and_the_page_that_of_the_command_line() {
    let reader = made(Reader::as_sold(), |_| {});
    let mut backup = compared(&reader).backup(TOOL, "2027-01-31").unwrap();
    let md5 = Hashes::of(&reader.flash).md5;
    assert_eq!(backup.size() as usize, reader.flash.len());
    assert!(backup.description(&reader.flash, &md5).unwrap_err().contains("address"));
    while let Some(question) = backup.next() {
        backup.answer(sent(&reader, &question));
    }
    let text = backup.description(&reader.flash, &md5).unwrap();
    assert_eq!(Description::parse(&text).unwrap().mac, "02:00:00:00:00:ab");
    assert_eq!(Backup::whole(&reader.flash, &text).as_ref(), Ok(&md5));

    let bench = Bench::new(&reader);
    let file = bench.folder.join("page.bin");
    fs::write(&file, &reader.flash).unwrap();
    fs::write(bench.folder.join("page.bin.toml"), &text).unwrap();
    let (end, out, _) = bench.check(&[port("/dev/reader")], &["--backup", file.to_str().unwrap()]);
    assert_eq!(end, End::Success, "{out}");
    has(&out, &["is the file that its description describes, read on 2027-01-31"]);
}

#[test]
fn what_the_chip_does_not_have_is_no_backup() {
    let reader = made(Reader::as_sold(), |_| {});
    let mut backup = compared(&reader).backup(TOOL, "2027-01-31").unwrap();
    while let Some(question) = backup.next() {
        backup.answer(sent(&reader, &question));
    }
    let md5 = Hashes::of(&reader.flash).md5;
    let mut other = reader.flash.clone();
    other[0x9000] ^= 1;
    assert!(backup.description(&other, &md5).unwrap_err().contains("checksum"));
    assert!(backup.description(&reader.flash[1..], &md5).unwrap_err().contains("bytes"));
    let text = backup.description(&reader.flash, &md5).unwrap();
    for (flash, text) in [(&other[..], &text[..]), (&reader.flash[1..], &text), (&reader.flash, "nothing")] {
        assert!(Backup::whole(flash, text).is_err());
    }
    // One word of the fuses not read: a backup only with a revision.
    for unread in 0..FUSES.len() {
        let reader = made(Reader::as_sold(), |r| r.fuses[unread] = None);
        let Some(mut backup) = compared(&reader).backup(TOOL, "2027-01-31") else { continue };
        while let Some(question) = backup.next() {
            backup.answer(sent(&reader, &question));
        }
        assert!(!Description::parse(&backup.description(&reader.flash, &md5).unwrap()).unwrap().revision.is_empty());
    }
    // A locked reader, and one whose chip did not say who it is.
    assert!(compared(&made(Reader::as_sold(), |r| r.fuses[2] = Some(1 << 20))).backup(TOOL, "").is_none());
    assert!(compared(&made(Reader::as_sold(), |r| r.security = None)).backup(TOOL, "").is_none());
}
