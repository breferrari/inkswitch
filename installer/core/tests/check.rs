//! What is found on a reader, and every reason to refuse it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use std::fs;

use inkswitch_core::image::Content;
use inkswitch_core::table::{self, Fault};
use inkswitch_core::{
    check, Answers, FlashRange, Inkswitch, Layout, Loader, Lock, Missing, Note, Operation, Profile, Refusal, Report,
    Step,
};
use support::{profile, profile_texts, repository, sources, Reader, FUSES};

fn report(change: impl FnOnce(&mut Reader)) -> Report {
    let mut reader = Reader::as_sold();
    change(&mut reader);
    reader.check().0
}

fn installed(change: impl FnOnce(&mut Reader)) -> Report {
    let mut reader = Reader::installed();
    change(&mut reader);
    reader.check().0
}

#[test]
fn a_reader_as_it_is_sold() {
    let report = report(|_| {});
    assert_eq!(report.refusals, []);
    assert_eq!(report.notes, []);
    assert_eq!(report.model, Some(profile().model));
    assert_eq!((report.layout, report.loader), (Some(Layout::Shipped), Some(Loader::Unknown)));
    assert_eq!(report.inkswitch, Some(Inkswitch::Absent));
    let names: Vec<_> = report
        .slots
        .iter()
        .map(|s| match &s.content {
            Content::Image(i) => (s.label.as_str(), i.length, i.details.as_ref().unwrap().name.len() > 2),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(names, [("app0", 5_887_504, true), ("app1", 5_360_960, true)]);
}

#[test]
fn a_reader_with_inkswitch() {
    let report = installed(|_| {});
    assert_eq!((report.refusals, report.notes), (vec![], vec![]));
    assert_eq!((report.layout, report.loader), (Some(Layout::Installed), Some(Loader::Ours)));
    assert_eq!(report.inkswitch, Some(Inkswitch::Whole));
    assert_eq!(report.slots[1].content, Content::None);
}

#[test]
fn nothing_but_the_listed_ranges_is_read() {
    for reader in [Reader::as_sold(), Reader::installed()] {
        let (_, asked) = reader.check();
        let ranges: Vec<FlashRange> =
            asked.iter().filter_map(|o| if let Operation::ReadFlash(r) = o { Some(*r) } else { None }).collect();
        assert_eq!((ranges[0].offset(), ranges[0].length()), (0, 0x9000));
        for r in &ranges[1..] {
            assert!(r.offset() >= 0x1_0000, "{r:?} is in nvs or otadata");
            assert!(r.length() <= 0x2000, "{r:?} is more than was needed");
        }
        assert!(asked.len() < 30, "{} questions", asked.len());
    }
}

#[test]
fn each_lock_alone() {
    type Change = fn(&mut Reader);
    let cases: [(Lock, Change); 15] = [
        (Lock::SecureBoot, |r| r.security.as_mut().unwrap().flags = 1),
        (Lock::SecureBoot, |r| r.fuses[2] = Some(1 << 20)),
        (Lock::FlashEncryption, |r| r.security.as_mut().unwrap().crypt_count = 1),
        (Lock::FlashEncryption, |r| r.fuses[1] = Some(1 << 18)),
        (Lock::FlashEncryption, |r| r.fuses[1] = Some(1 << 19)),
        (Lock::FlashEncryption, |r| r.fuses[1] = Some(1 << 20)),
        (Lock::SecureDownload, |r| r.security.as_mut().unwrap().flags = 4),
        (Lock::SecureDownload, |r| r.fuses[3] = Some(1 << 5)),
        (Lock::DownloadModeOff, |r| r.fuses[3] = Some(1)),
        (Lock::UsbOff, |r| r.fuses[2] = Some(1 << 23)),
        (Lock::UsbDownloadOff, |r| r.fuses[3] = Some(1 << 4)),
        (Lock::UsbDownloadOff, |r| r.fuses[3] = Some(1 << 31)),
        (Lock::Other(1 << 8), |r| r.security.as_mut().unwrap().flags = 1 << 8),
        (Lock::Other(2), |r| r.security.as_mut().unwrap().flags = 2),
        (Lock::Other(1 << 31), |r| r.security.as_mut().unwrap().flags = 1 << 31),
    ];
    for (lock, change) in cases {
        assert_eq!(report(change).refusals, [Refusal::Locked(lock)]);
    }
}

/// The locked unit of research-installer.md, section 4, had three fuses burned. The words are made from their names.
#[test]
fn the_three_fuses_of_a_locked_reader() {
    let (usb, usb_download, otg_download) = (1 << 23, 1 << 4, 1 << 31);
    let refusals = report(|r| (r.fuses[2], r.fuses[3]) = (Some(usb), Some(usb_download | otg_download))).refusals;
    assert_eq!(refusals, [Refusal::Locked(Lock::UsbOff), Refusal::Locked(Lock::UsbDownloadOff)]);
}

#[test]
fn every_reason_and_not_only_the_first() {
    let refusals = report(|r| {
        r.security.as_mut().unwrap().flags = 1;
        r.fuses[3] = Some(1);
        r.fuses[1] = None;
        r.flash[0x8000..0x9000].fill(0xFF);
    })
    .refusals;
    assert_eq!(refusals.len(), 4, "{refusals:?}");
    assert!(refusals.contains(&Refusal::TableFault(Fault::Empty)));
}

#[test]
fn what_cannot_be_read_is_never_taken_for_nothing_set() {
    assert_eq!(report(|r| r.security = None).refusals, [Refusal::SecurityUnreadable]);
    assert_eq!(report(|r| r.flash_id = None).refusals, [Refusal::FlashIdUnreadable]);
    assert_eq!(report(|r| (r.security, r.flash_id) = (None, None)).refusals, [Refusal::NoAnswer]);
    // The five with the locks. The other three are for whoever writes a new firmware: tests/revisions.rs.
    for (i, address) in FUSES.into_iter().enumerate().take(5) {
        let refusals = report(|r| r.fuses[i] = None).refusals;
        assert!(matches!(refusals[..], [Refusal::FuseUnreadable(f)] if f.address() == address));
    }
    for readable in [0, 0x8000, 0x9000, 0x1_1000, 0x80_0000] {
        assert_eq!(report(|r| r.readable = readable).refusals, [Refusal::FlashUnreadable], "{readable:#x}");
    }
}

#[test]
fn an_answer_of_another_length_is_none() {
    let range = FlashRange::new(0, 0x9000, 0x100_0000).unwrap();
    let start = &Reader::as_sold().flash[..0x9001];
    for (length, taken) in [(0x9000, true), (0x9001, false), (0x8FFF, false), (0, false)] {
        let mut answers = Answers::default();
        answers.security(Reader::as_sold().security);
        answers.flash_id(Reader::as_sold().flash_id);
        let Step::Ask(mut next) = check(&[profile()], &answers) else { panic!("no question") };
        while let Operation::ReadFuse(register) = next {
            answers.fuse(register, Some(0));
            let Step::Ask(question) = check(&[profile()], &answers) else { panic!("no question") };
            next = question;
        }
        assert_eq!(next, Operation::ReadFlash(range));
        answers.flash(range, Some(start[..length].to_vec()));
        let goes_on = matches!(check(&[profile()], &answers), Step::Ask(_));
        assert_eq!(goes_on, taken, "{length:#x}");
    }
}

#[test]
fn a_reader_that_no_profile_has() {
    assert_eq!(report(|r| r.security.as_mut().unwrap().chip_id = 5).refusals, [Refusal::UnknownChip(5)]);
    let smaller = report(|r| r.flash_id.as_mut().unwrap().device = 0x4017);
    assert_eq!(smaller.refusals, [Refusal::UnknownFlash(0x20, 0x4017)]);
    let odd = report(|r| r.flash_id.as_mut().unwrap().device = 0x40FF);
    assert_eq!(odd.refusals, [Refusal::UnknownFlash(0x20, 0x40FF)]);
    let newer = report(|r| r.flash_id.as_mut().unwrap().revision = "v0.3".to_owned());
    assert_eq!((newer.refusals, newer.notes), (vec![], vec![Note::NewRevision("v0.3".to_owned())]));
}

#[test]
fn a_table_that_is_not_known() {
    let other = support::table(&[(1, 2, 0x9000, 0x5000, "nvs"), (0, 0x10, 0x1_0000, 0x10_0000, "app0")]);
    let unknown = report(|r| r.put(0x8000, &other));
    assert_eq!((unknown.refusals, unknown.slots, unknown.model), (vec![Refusal::UnknownTable], vec![], None));
    // With inkswitch's loader it is another build's, and there is a way on.
    let earlier = installed(|r| r.put(0x8000, &support::earlier_table()));
    assert_eq!((&earlier.refusals[..], earlier.loader), (&[Refusal::OtherInkswitch][..], Some(Loader::Ours)));
    assert!(earlier.refusals[0]
        .to_string()
        .contains("restore the backup from before that install, then install again"));
    // One byte of a name: the entries still parse, and the MD5 says that it is not what was written.
    assert_eq!(report(|r| r.flash[0x800C] ^= 1).refusals, [Refusal::TableChecksum]);
    assert_eq!(report(|r| r.flash[0x8000] = 0).refusals, [Refusal::TableFault(Fault::Damaged)]);
}

/// The table that inkswitch writes, with another type for the small partition, or with the flag on these partitions.
fn ours(small: u8, readonly: &[&str]) -> Vec<u8> {
    let flags = |p: &str| if readonly.contains(&p) { table::READONLY } else { 0 };
    ours_with(small, flags, "littlefs")
}

fn ours_with(small: u8, flags: impl Fn(&str) -> u32, name: &str) -> Vec<u8> {
    let mut parts = support::profile().installed;
    for p in &mut parts {
        p.flags = flags(&p.label);
        if p.label == "littlefs" {
            p.subtype = small;
            name.clone_into(&mut p.label);
        }
    }
    table::build(&parts).unwrap()
}

#[test]
fn every_table_of_inkswitch_is_known() {
    for small in [0x83, 0x82] {
        for readonly in [&[][..], &["app0", "app1"]] {
            let report = installed(|r| r.put(0x8000, &ours(small, readonly)));
            assert_eq!(
                (&report.refusals[..], report.inkswitch),
                (&[][..], Some(Inkswitch::Whole)),
                "{small:#x} {readonly:?}"
            );
        }
    }
    // Anything else was not written by inkswitch.
    let refused = [
        (0x81, &[][..]),
        (0x83, &["app0"]),
        (0x82, &["app1"]),
        (0x83, &["app0", "app1", "menu"]),
        (0x82, &["app0", "app1", "menu"]),
    ];
    for (small, readonly) in refused {
        let report = installed(|r| r.put(0x8000, &ours(small, readonly)));
        assert_eq!(report.refusals, [Refusal::OtherInkswitch], "{small:#x} {readonly:?}");
    }
    // Another name for the small partition, and flags that nobody here knows, such as the one for encryption.
    let slots = |flags: u32| move |p: &str| if p.starts_with("app") { flags } else { 0 };
    for (what, table) in [
        ("name", ours_with(0x82, slots(table::READONLY), "spiffs")),
        ("encrypted", ours_with(0x83, slots(1), "littlefs")),
        ("both flags", ours_with(0x82, slots(3), "littlefs")),
        ("one on otadata", ours_with(0x83, |p| u32::from(p == "otadata"), "littlefs")),
    ] {
        assert_eq!(installed(|r| r.put(0x8000, &table)).refusals, [Refusal::OtherInkswitch], "{what}");
    }
}

#[test]
fn inkswitch_half_there() {
    let partial = |missing: &[Missing]| Some(Inkswitch::Partial(missing.to_vec()));
    let ours = support::image(None, "inkswitch loader: ");
    let foreign = support::image(None, "another");
    assert_eq!(report(|r| r.put(0, &ours)).inkswitch, partial(&[Missing::Table]));
    assert_eq!(installed(|r| r.put(0, &foreign)).inkswitch, partial(&[Missing::Loader]));
    assert_eq!(installed(|r| r.flash[0xF5_0000] = 0).inkswitch, partial(&[Missing::Menu]));
    let app = support::image(Some("another"), "");
    assert_eq!(installed(|r| r.put(0xF5_0000, &app)).inkswitch, partial(&[Missing::Menu]));
    let cut = installed(|r| r.flash[..0x1000].fill(0xFF));
    assert_eq!((cut.loader, cut.inkswitch), (Some(Loader::Broken), partial(&[Missing::Loader])));
}

#[test]
fn notes_that_are_no_refusal() {
    let noted = |r: Report| (r.refusals, r.notes);
    assert_eq!(noted(report(|r| r.fuses[0] = Some(4))), (vec![], vec![Note::FusesWriteProtected(4)]));
    assert_eq!(noted(report(|r| r.fuses[4] = Some(1 << 12))), (vec![], vec![Note::ForcedDownloadOff]));
    assert_eq!(noted(report(|r| r.fuses[4] = Some(1 << 13))), (vec![], vec![Note::UsbOtgOff]));
    let chip = report(|r| r.flash[0x1_000C] = 5);
    assert_eq!(noted(chip), (vec![], vec![Note::OtherChip("app0".to_owned())]));

    let record = fs::read(repository().join("common/testdata/record-v1.bin")).unwrap();
    assert_eq!(noted(installed(|r| r.put(0xFC_F000, &record))), (vec![], vec![]));
    assert_eq!(noted(installed(|r| r.put(0xFC_E000, &record[..99]))), (vec![], vec![Note::RecordDamaged]));
    let with_hash = fs::read(repository().join("common/testdata/record-v1-with-hash.bin")).unwrap();
    assert_eq!(noted(installed(|r| r.put(0xFC_E000, &with_hash))), (vec![], vec![]));
    let mut later = record;
    later[4] = 2;
    let crc = inkswitch_core::crc32(&later[..248]).to_le_bytes();
    later[248..].copy_from_slice(&crc);
    assert_eq!(noted(installed(|r| r.put(0xFC_E000, &later))), (vec![], vec![Note::RecordLater]));
}

#[test]
fn a_range_never_leaves_the_flash() {
    let size = 0x100_0000;
    assert!(FlashRange::new(0, size, size).is_some());
    for (offset, length) in [(0, 0), (0, size + 1), (size, 1), (1, size), (u32::MAX, 2), (2, u32::MAX)] {
        assert_eq!(FlashRange::new(offset, length, size), None);
    }
}

#[test]
fn a_profile_with_a_fault_is_refused() {
    let (toml, csv) = profile_texts();
    assert!(Profile::parse(&toml, &csv).unwrap().loader_sha256.is_none());
    let known = toml.replace("sha256 = \"\"", &format!("sha256 = \"{}\"", "5a".repeat(32)));
    let known = Profile::parse(&known, &csv).unwrap();
    assert_eq!(known.loader_sha256, Some([0x5A; 32]));
    for (from, to) in
        [("303A:1001", "303A"), ("16777216", "-1"), ("model =", "name ="), ("sha256 = \"\"", "sha256 = \"5a\"")]
    {
        assert!(toml.contains(from));
        assert!(Profile::parse(&toml.replacen(from, to, 1), &csv).is_err(), "{from}");
    }
    assert!(Profile::parse(&toml, "nvs, data, nvs, 0x9000").is_err());
    assert!(Profile::parse(&toml, "nvs, data, other, 0x9000, 0x1000").is_err());
}

#[test]
fn the_core_reaches_nothing_outside() {
    let all = sources();
    for (path, text) in &all {
        for word in [
            "std::fs",
            "std::net",
            "std::process",
            "std::env",
            "std::io",
            "std::os",
            "std::thread",
            "std::{",
            "include_",
        ] {
            assert!(!text.contains(word), "{} has {word}", path.display());
        }
    }
    assert!(all.len() >= 12);
    assert!(all.iter().any(|(path, _)| path.ends_with("lead/look.rs")), "the folders are not looked into");
}
