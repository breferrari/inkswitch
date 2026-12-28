//! `inkswitch install`, against the stand-in, which writes to a file. No test here can reach a reader.
#![cfg(all(unix, feature = "install"))]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod bench;
#[path = "../../core/tests/support/mod.rs"]
mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt;

use bench::{has, last_look, port, Bench};
use inkswitch::End;
use support::made::{built, firmware, sold};
use support::Reader;

const UNDEFINED: u32 = u32::MAX;
const YES: &str = "yes\n";

struct Try {
    bench: Bench,
    file: String,
    build: String,
}

impl Try {
    /// A reader with its checked backup and a build.
    fn new(reader: &Reader) -> Self {
        let bench = Bench::new(reader);
        let path = |name: &str| bench.folder.join(name).to_str().unwrap().to_owned();
        let (file, build) = (path("reader.bin"), path("build"));
        fs::create_dir(&build).unwrap();
        fs::write(format!("{build}/bootloader.bin"), built().loader).unwrap();
        fs::write(format!("{build}/inkswitch_menu.bin"), built().menu).unwrap();
        let (end, out, _) = bench.run("backup", &[port("/dev/reader")], &[&file]);
        assert_eq!(end, End::Success, "{out}");
        fs::remove_file(bench.folder.join("log")).unwrap();
        Self { bench, file, build }
    }

    fn say(mut self, key: &str, value: &str) -> Self {
        self.bench = self.bench.say(key, value);
        self
    }

    fn install(&mut self, typed: &str, names: &[&str]) -> (End, String, Vec<String>) {
        typed.clone_into(&mut self.bench.typed);
        let _ = fs::remove_file(self.bench.folder.join("log"));
        let mut args = vec!["--backup", &self.file, "--build", &self.build];
        names.iter().for_each(|n| args.extend(["--name", n]));
        self.bench.run("install", &[port("/dev/reader")], &args)
    }

    fn flash(&self) -> Vec<u8> {
        fs::read(self.bench.folder.join("flash")).unwrap()
    }

    fn there(&self, ending: &str) -> bool {
        fs::exists(format!("{}{ending}", self.file)).unwrap()
    }
}

fn two() -> Reader {
    sold([Some(&firmware("one", 5000)), Some(&firmware("two", 9000))], [Some((7, 2)), Some((8, 2))])
}

fn one_in_the_second() -> Reader {
    sold([None, Some(&firmware("two", 9000))], [None, Some((2, UNDEFINED))])
}

fn count(log: &[String], command: &str) -> usize {
    log.iter().filter(|l| l.contains(command)).count()
}

#[test]
fn an_install() {
    let reader = two();
    let mut it = Try::new(&reader);
    let (end, out, log) = it.install(YES, &["One", "Two"]);
    assert_eq!(end, End::Success, "{out}");
    let asked = &out[..out.find("Type yes").unwrap()];
    has(asked, &["This was tried on one reader so far", "on the cable", "\"One\"", "\"Two\"", "does not start"]);
    has(asked, &["write-flash --flash-mode keep --flash-freq keep --flash-size keep 0 '", &it.file]);

    // What the list gives, the way the core's own tests make it.
    let flash = it.flash();
    let (_, checked, _) = it.bench.check(&[port("/dev/reader")], &[]);
    has(&checked, &["inkswitch:  installed", "Loader:     inkswitch's"]);
    assert!(
        flash[0x7B_0000..].starts_with(&firmware("two", 9000)) && flash[0x1_0000..].starts_with(&firmware("one", 5000))
    );
    for own in [0x9000..0xE000, 0xFD_0000..0x100_0000] {
        assert!(flash[own.clone()] == reader.flash[own], "what is the firmwares' own was touched");
    }

    // Each write is compared by a start of its own, and only the last start resets the reader.
    let first = log.iter().position(|l| l.contains("write-flash")).unwrap();
    assert!(count(&log[..first], "verify-flash") >= 2, "{log:#?}");
    for (i, line) in log.iter().enumerate().filter(|(_, l)| l.contains("write-flash")) {
        let at = |l: &str| l.split(" keep ").last().unwrap().split(' ').next().unwrap().to_owned();
        assert!(log[i + 1].contains("verify-flash") && at(&log[i + 1]) == at(line), "{log:#?}");
    }
    assert_eq!(count(&log, "hard-reset"), 1);
    assert!(log.last().unwrap().contains("hard-reset"));

    let originals = fs::read(format!("{}.originals", it.file)).unwrap();
    assert!(originals == reader.flash[..0x9000]);
    for ending in [".originals", ".originals.toml", ".install"] {
        let mode = fs::metadata(format!("{}{ending}", it.file)).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600, "{ending}");
    }
    let note = fs::read_to_string(format!("{}.install", it.file)).unwrap();
    assert!(!note.contains("1a:2b") && !note.contains("One"), "{note}");

    let (end, out, log) = it.install(YES, &["One", "Two"]);
    assert_eq!((end, count(&log, "write-flash")), (End::Success, 0), "{out}");
    has(&out, &["installed already"]);

    // The menu app wrote the record since.
    let mut flash = it.flash();
    flash[0xFC_E000 + 10] ^= 1;
    fs::write(it.bench.folder.join("flash"), flash).unwrap();
    let (end, out, log) = it.install(YES, &["One", "Two"]);
    assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{out}");
    has(&out, &["inkswitch is on this reader", "Nothing was written"]);
}

/// The names are asked for, and one is suggested if the firmware has one of its own.
#[test]
fn names_that_are_typed() {
    let mut it = Try::new(&one_in_the_second());
    let (end, out, log) = it.install("Mine\nyes\n", &[]);
    assert_eq!(end, End::Success, "{out}");
    has(&out, &["the second slot", "moves from the second slot to the first", "\"Mine\""]);
    assert!(count(&log, "write-flash") > 0);
}

#[test]
fn nothing_is_written_without_a_yes() {
    for typed in ["", "y\n", "no\n", "\n", "yes please\n"] {
        let mut it = Try::new(&two());
        let before = it.flash();
        let (end, out, log) = it.install(typed, &["One", "Two"]);
        assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{typed:?}: {out}");
        assert!(it.flash() == before && !it.there(".originals") && !it.there(".install"));
        has(&out, &["Nothing was written"]);
        assert!(log.last().unwrap().contains("hard-reset"));
    }
}

#[test]
fn every_refusal_writes_nothing() {
    type Change = fn(&mut Try);
    let cases: [(&str, Change, &str); 9] = [
        ("no backup", |t| fs::remove_file(&t.file).unwrap(), "cannot be read"),
        ("no description", |t| fs::remove_file(format!("{}.toml", t.file)).unwrap(), "does not pass"),
        (
            "a changed backup",
            |t| {
                let mut bytes = fs::read(&t.file).unwrap();
                bytes[0x2_0000] ^= 1;
                fs::write(&t.file, bytes).unwrap();
            },
            "does not pass",
        ),
        (
            "another reader",
            |t| {
                let name = format!("{}.toml", t.file);
                let text = fs::read_to_string(&name).unwrap().replace("1a:2b:3c:4d:5e:6f", "1a:2b:3c:4d:5e:70");
                fs::write(name, text).unwrap();
            },
            "another reader",
        ),
        ("no build", |t| fs::remove_file(format!("{}/bootloader.bin", t.build)).unwrap(), "bootloader.bin"),
        ("not our menu", |t| fs::write(format!("{}/inkswitch_menu.bin", t.build), "x").unwrap(), "not whole"),
        (
            "somebody wrote to the reader",
            |t| {
                let mut flash = t.flash();
                flash[0x1_0040] ^= 1;
                fs::write(t.bench.folder.join("flash"), flash).unwrap();
            },
            "Nothing was written",
        ),
        ("other originals", |t| fs::write(format!("{}.originals", t.file), "x").unwrap(), ".originals"),
        (
            "a link at the originals",
            |t| std::os::unix::fs::symlink("/nowhere", format!("{}.originals", t.file)).unwrap(),
            ".originals",
        ),
    ];
    for (name, change, why) in cases {
        let mut it = Try::new(&two());
        change(&mut it);
        let before = it.flash();
        let (end, out, log) = it.install(YES, &["One", "Two"]);
        assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{name}: {out}");
        assert!(it.flash() == before, "{name}");
        has(&out, &[why]);
    }
    let mut other = Try::new(&two());
    let mut now = Reader::installed();
    now.put(0x8000, &support::earlier_table());
    fs::write(other.bench.folder.join("flash"), &now.flash).unwrap();
    let (end, out, log) = other.install(YES, &["One", "Two"]);
    assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{out}");
    has(&out, &["another build of inkswitch", "brings it back as it was"]);

    let mut locked = Try::new(&two()).say("flags", "0x00000001");
    let (end, out, log) = locked.install(YES, &["One", "Two"]);
    assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{out}");
    assert!(!out.contains("cut off"), "{out}");
}

/// Fails at each write in turn. The second run ends in the flash of an install that was not cut.
#[test]
fn a_cut_at_each_write() {
    let cases = [(two(), vec!["One", "Two"]), (one_in_the_second(), vec!["Two"])];
    let whole = cases.each_ref().map(|(reader, names)| {
        let mut whole = Try::new(reader);
        let writes = count(&whole.install(YES, names).2, "write-flash");
        assert!(writes >= 5);
        (writes, whole.flash())
    });
    std::thread::scope(|scope| {
        for ((reader, names), (writes, want)) in cases.iter().zip(&whole) {
            for how in ["before", "middle", "after", "wrong"] {
                scope.spawn(move || (1..=*writes).for_each(|number| cut(reader, names, number, how, want)));
            }
        }
    });
}

/// What is printed can be pasted into a shell, whatever the owner calls a firmware.
#[test]
fn a_command_to_paste() {
    let mut it = Try::new(&two()).say("cut", "1 before");
    let (_, out, _) = it.install(YES, &["It's $HOME", "Two"]);
    has(&out, &[r"--name 'It'\''s $HOME' --name 'Two'"]);
}

fn cut(reader: &Reader, names: &[&str], number: usize, how: &str, want: &[u8]) {
    let case = format!("{names:?}, write {number}, {how}");
    let mut it = Try::new(reader).say("cut", &format!("{number} {how}"));
    let (end, out, log) = it.install(YES, names);
    assert_eq!(end, End::Failure, "{case}: {out}");
    assert_eq!(count(&log, "write-flash"), number, "{case}: a write is never tried again");
    assert_eq!(count(&log, "hard-reset"), 0, "{case}: no firmware runs in the middle of the list");
    has(&out, &["with the same backup", "should be in download mode", "--name", "write-flash --flash-mode keep"]);
    let at = log.iter().rfind(|l| l.contains("write-flash")).unwrap();
    let start = at.contains(" keep 0x0 ") || at.contains(" keep 0x8000 ");
    has(&out, &[if start { "Reset does not help" } else { "You may reset it: that starts a firmware" }]);
    if how == "wrong" {
        has(&out, &["does not hold what was written"]);
    }

    it = it.say("cut", "0 ");
    let table_is_damaged = it.bench.check(&[port("/dev/reader")], &[]).0 == End::Refusal;
    let (end, out, log) = it.install(YES, names);
    if table_is_damaged {
        // Only the backup helps then, and the reader is not touched again.
        assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{case}: {out}");
        assert_ne!(how, "before", "{case}");
        assert_ne!(how, "after", "{case}");
        has(&out, &["write-flash --flash-mode keep"]);
        return;
    }
    assert_eq!(end, End::Success, "{case}: {out}");
    assert!(it.flash() == want, "{case}");
}

/// The first slot is compared again before the second firmware leaves its old place.
#[test]
fn the_first_slot_is_compared_before_the_second_moves() {
    let mut it = Try::new(&two());
    let (_, out, log) = it.install(YES, &["One", "Two"]);
    let moved = log.iter().position(|l| l.contains("write-flash") && l.contains(" 0x7b0000 ")).unwrap();
    assert!(log[moved - 1].contains("verify-flash") && log[moved - 1].contains(" 0x10000 "), "{out}\n{log:#?}");
}

/// The question may stand there for hours. The reader that answers after it has to be the one from before.
#[test]
fn another_reader_after_the_yes() {
    let mut it = Try::new(&two());
    let (_, _, log) = it.install(YES, &["One", "Two"]);
    let look = last_look(&log).to_string();
    let mut it = Try::new(&two()).say("swap", &look);
    let (end, out, log) = it.install(YES, &["One", "Two"]);
    assert!(out.contains("Type yes"), "{out}");
    assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{out}");
    has(&out, &["from another reader", "Nothing was written"]);
}

/// The second firmware leaves its place only while the first one is whole.
#[test]
fn a_first_slot_that_changed_keeps_the_second() {
    let reader = two();
    let mut it = Try::new(&reader).say("rot", "1 0x10100");
    let (end, out, log) = it.install(YES, &["One", "Two"]);
    assert_eq!((end, count(&log, "write-flash")), (End::Failure, 1), "{out}");
    has(&out, &["Stopped at 2 of", "has to be whole now"]);
    assert!(it.flash()[0x7F_0000..].starts_with(&firmware("two", 9000)), "the last whole firmware is gone");
}
