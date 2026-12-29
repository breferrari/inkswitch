//! `inkswitch backup` and `check --backup`, against the stand-in.
#![cfg(unix)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod bench;
#[path = "../../core/tests/support/mod.rs"]
mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use bench::{has, port, Bench};
use inkswitch::End;
use support::Reader;

/// A bench and the path for its backup.
fn bench(reader: &Reader) -> (Bench, String) {
    let bench = Bench::new(reader);
    let file = bench.folder.join("reader.bin").to_str().unwrap().to_owned();
    (bench, file)
}

/// What the bench's folder has beside the stand-in's own files.
fn left(bench: &Bench) -> Vec<String> {
    let names = fs::read_dir(&bench.folder).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap());
    let mut names: Vec<String> = names.filter(|n| n.starts_with("reader")).collect();
    names.sort();
    names
}

#[test]
fn a_backup_and_its_check() {
    let reader = Reader::as_sold();
    let (bench, file) = bench(&reader);
    let (end, out, log) = bench.run("backup", &[port("/dev/reader")], &[&file]);
    assert_eq!(end, End::Success, "{out}");
    has(&out, &["saved networks and passwords included", "Nothing is written to it", "the same MD5", &file]);
    assert!(out.trim_end().ends_with("they hold your saved networks and passwords."), "{out}");
    assert!(fs::read(&file).unwrap() == reader.flash);
    assert_eq!(left(&bench), ["reader.bin", "reader.bin.toml"]);
    for name in left(&bench) {
        let mode = fs::metadata(bench.folder.join(&name)).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600, "{name}");
    }
    let description = fs::read_to_string(format!("{file}.toml")).unwrap();
    has(&description, &["# Private", "1a:2b:3c:4d:5e:6f", "compared_with_chip_by_esptool = \"5.7.0\""]);

    let tail = &log[log.len() - 3..];
    assert!(tail[0].contains(&format!("--after no-reset-stub read-flash 0x0 0x1000000 {file}.unchecked")), "{log:#?}");
    assert!(tail[1].contains("--after no-reset-stub verify-flash"));
    assert!(tail[2].contains("--after watchdog-reset"));

    let (end, out, _) = bench.check(&[], &["--backup", &file]);
    assert_eq!(end, End::Success, "{out}");
    has(&out, &["is the file that its description describes", "calls itself YACP", "not installed"]);
}

/// Two of the fuse words with the revisions have more in them. It is shown nowhere, and is not kept beside the backup.
#[test]
fn no_fuse_word_is_told() {
    let mut reader = Reader::as_sold();
    (reader.fuses[5], reader.fuses[6], reader.fuses[7]) = (Some(0x1234_5670), Some(0xA2B3_C4D5), Some(0x1D2E_3F41));
    let (bench, file) = bench(&reader);
    let (end, out, _) = bench.run("backup", &[port("/dev/reader")], &[&file]);
    assert_eq!(end, End::Success, "{out}");
    let (end, checked, _) = bench.check(&[port("/dev/reader")], &[]);
    assert_eq!(end, End::Success, "{checked}");
    let told = [out, checked, fs::read_to_string(format!("{file}.toml")).unwrap()].concat().to_lowercase();
    for word in [0x1234_5670_u32, 0xA2B3_C4D5, 0x1D2E_3F41] {
        assert!(!told.contains(&format!("{word:x}")) && !told.contains(&word.to_string()), "{told}");
    }
}

#[test]
fn a_backup_that_others_can_read_says_so() {
    for (rights, wide) in [("644", true), ("640", true), ("604", true), ("600", false), ("700", false)] {
        let (bench, file) = bench(&Reader::as_sold());
        let bench = bench.say("rights", rights);
        let (end, out, _) = bench.run("backup", &[port("/dev/reader")], &[&file]);
        assert_eq!(end, End::Success, "{rights}: the backup is whole\n{out}");
        assert_eq!(out.contains("can read"), wide, "{rights}: {out}");
        if wide {
            has(&out, &["saved networks and passwords", "Move both files to another disk"]);
            assert!(out.find("Keep both").unwrap() < out.find("can read").unwrap(), "{out}");
        }
    }
}

#[test]
fn a_backup_that_was_changed_does_not_pass() {
    let (bench, file) = bench(&Reader::as_sold());
    assert_eq!(bench.run("backup", &[port("/dev/reader")], &[&file]).0, End::Success);
    let (sound, description) = (fs::read(&file).unwrap(), fs::read_to_string(format!("{file}.toml")).unwrap());

    let last = sound.len() - 1;
    for at in [0, 0x9000, last / 2, last] {
        let mut changed = sound.clone();
        changed[at] ^= 1;
        fs::write(&file, changed).unwrap();
        let (end, out, _) = bench.check(&[], &["--backup", &file]);
        assert_eq!(end, End::Refusal, "byte {at:#x}");
        has(&out, &["does not pass", "changed after it was made"]);
    }
    let longer = [sound.as_slice(), &[0]].concat();
    for content in [&sound[..last], &longer, &[]] {
        fs::write(&file, content).unwrap();
        let (end, out, _) = bench.check(&[], &["--backup", &file]);
        assert_eq!(end, End::Refusal);
        has(&out, &["does not pass", "its description says 16777216"]);
    }
    fs::write(&file, &sound).unwrap();
    assert_eq!(bench.check(&[], &["--backup", &file]).0, End::Success);
    for text in
        ["", "format = 1", &description.replace("format = 1", "format = 2"), &description.replace("sha256", "sha")]
    {
        fs::write(format!("{file}.toml"), text).unwrap();
        let (end, out, _) = bench.check(&[], &["--backup", &file]);
        assert_eq!(end, End::Refusal, "{text}");
        has(&out, &["does not pass"]);
    }
    fs::remove_file(format!("{file}.toml")).unwrap();
    assert_eq!(bench.check(&[], &["--backup", &file]).0, End::Refusal);
    assert_eq!(bench.check(&[], &["--backup", "/nowhere/reader.bin"]).0, End::Refusal);
}

#[test]
fn nothing_is_left_of_a_backup_that_fails() {
    for fail in ["read-flash", "verify-flash", "differs", "silent", "short", "flash-id", "get-security-info flash-id"] {
        let (bench, file) = bench(&Reader::as_sold());
        let bench = bench.say("fail", fail);
        let (end, out, log) = bench.run("backup", &[port("/dev/reader")], &[&file]);
        assert_eq!(end, End::Failure, "{fail}: {out}");
        has(&out, &["There is no backup"]);
        assert_eq!(left(&bench), Vec::<String>::new(), "{fail}");
        assert!(log.last().unwrap().contains("--after watchdog-reset"), "{fail}");
        let compared = log.iter().filter(|l| l.contains("verify-flash")).count();
        assert_eq!(compared, usize::from(["verify-flash", "differs", "silent"].contains(&fail)), "{fail}");
    }
}

#[test]
fn a_backup_whose_reader_does_not_restart() {
    let (bench, file) = bench(&Reader::as_sold());
    let bench = bench.say("fail", "restart");
    let (end, out, _) = bench.run("backup", &[port("/dev/reader")], &[&file]);
    assert_eq!((end, left(&bench).len()), (End::Failure, 2));
    let (whole, restart) = (out.find("The backup is whole").unwrap(), out.find("could not be restarted").unwrap());
    assert!(whole < restart, "{out}");
    assert_eq!(bench.check(&[], &["--backup", &file]).0, End::Success);
}

#[test]
fn a_file_that_is_there_stays() {
    for ending in ["", ".toml", ".unchecked"] {
        let (bench, file) = bench(&Reader::as_sold());
        fs::write(format!("{file}{ending}"), "mine").unwrap();
        let (end, out, log) = bench.run("backup", &[port("/dev/reader")], &[&file]);
        assert_eq!((end, log.len()), (End::Refusal, 0), "{out}");
        assert_eq!(fs::read_to_string(format!("{file}{ending}")).unwrap(), "mine");
        has(&out, &[if ending == ".unchecked" { "Delete it first" } else { "never overwrites" }]);
    }
}

#[test]
fn a_file_that_appears_meanwhile_stays() {
    for ending in ["", ".toml"] {
        let (bench, file) = bench(&Reader::as_sold());
        let name = format!("{file}{ending}");
        let bench = bench.say("appears", &name);
        let (end, out, _) = bench.run("backup", &[port("/dev/reader")], &[&file]);
        assert_eq!(end, End::Failure, "{out}");
        assert_eq!(fs::read_to_string(&name).unwrap(), "somebody else's");
        assert_eq!(left(&bench), [PathBuf::from(&name).file_name().unwrap().to_str().unwrap()]);
    }
}

#[test]
fn a_reader_that_cannot_have_inkswitch() {
    let mut locked = Reader::as_sold();
    locked.security.as_mut().unwrap().flags = 1;
    locked.fuses[1] = Some(1 << 18);
    let (sound, file) = bench(&locked);
    let (end, out, _) = sound.run("backup", &[port("/dev/reader")], &[&file]);
    assert_eq!(end, End::Success, "{out}");
    has(&out, &["cannot be installed on this reader", "secure boot is on", "encrypted bytes"]);

    let mut odd = Reader::as_sold();
    odd.flash[0x8000..0x9000].fill(0xFF);
    let (unknown, file) = bench(&odd);
    assert_eq!(unknown.run("backup", &[port("/dev/reader")], &[&file]).0, End::Success);
    let (end, out, _) = unknown.check(&[], &["--backup", &file]);
    assert_eq!(end, End::Success);
    has(&out, &["fits no reader", "no partition table"]);

    let mut closed = Reader::as_sold();
    closed.security.as_mut().unwrap().flags = 4;
    let (none, file) = bench(&closed);
    let (end, out, log) = none.run("backup", &[port("/dev/reader")], &[&file]);
    assert_eq!((end, left(&none).len()), (End::Failure, 0));
    has(&out, &["secure download mode allows no read"]);
    assert!(!log.iter().any(|l| l.contains("0x1000000")));
}

#[test]
fn a_name_that_looks_like_an_option_or_has_no_folder() {
    let (bench, _) = bench(&Reader::as_sold());
    let file = bench.folder.join("none/reader.bin");
    let (end, out, _) = bench.run("backup", &[port("/dev/reader")], &[file.to_str().unwrap()]);
    assert_eq!(end, End::Failure);
    has(&out, &["There is no backup"]);
    let (end, _, log) = bench.run("backup", &[port("/dev/reader")], &["--erase"]);
    assert_eq!(end, End::Failure);
    assert!(!log.iter().any(|l| l.contains("--erase")));
}
