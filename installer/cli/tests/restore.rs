//! `inkswitch restore`, against the stand-in, which writes to a file. No test here can reach a reader.
#![cfg(all(unix, feature = "install"))]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod bench;
#[path = "../../core/tests/support/mod.rs"]
mod support;

use std::fs;

use bench::{has, last_look, port, Bench};
use inkswitch::End;
use support::Reader;

struct Try {
    bench: Bench,
    file: String,
    backup: Vec<u8>,
}

impl Try {
    /// A checked backup of one reader, which has `now` on it since.
    fn new(then: &Reader, now: &Reader) -> Self {
        let bench = Bench::new(then);
        let file = bench.folder.join("reader.bin").to_str().unwrap().to_owned();
        let (end, out, _) = bench.run("backup", &[port("/dev/reader")], &[&file]);
        assert_eq!(end, End::Success, "{out}");
        fs::write(bench.folder.join("flash"), &now.flash).unwrap();
        Self { bench, file, backup: then.flash.clone() }
    }

    fn say(mut self, key: &str, value: &str) -> Self {
        self.bench = self.bench.say(key, value);
        self
    }

    fn restore(&mut self, typed: &str) -> (End, String, Vec<String>) {
        typed.clone_into(&mut self.bench.typed);
        let _ = fs::remove_file(self.bench.folder.join("log"));
        self.bench.run("restore", &[port("/dev/reader")], &[&self.file])
    }

    fn flash(&self) -> Vec<u8> {
        fs::read(self.bench.folder.join("flash")).unwrap()
    }
}

fn count(log: &[String], command: &str) -> usize {
    log.iter().filter(|l| l.contains(command)).count()
}

fn damaged() -> Reader {
    let mut reader = Reader::installed();
    reader.put(0, &[0xFF; 0x9000]);
    reader
}

#[test]
fn a_restore() {
    for now in [Reader::installed(), damaged()] {
        let mut it = Try::new(&Reader::as_sold(), &now);
        fs::write(format!("{}.install", it.file), "2026-12-28 installed\n").unwrap();
        let (end, out, log) = it.restore("yes\n");
        assert_eq!(end, End::Success, "{out}");
        assert!(it.flash() == it.backup);
        let asked = &out[..out.find("Type yes").unwrap()];
        has(
            asked,
            &["Everything on the reader is replaced", "networks", "The card stays", "minutes", "does not start"],
        );
        has(asked, &["app0:       calls itself YACP 2.1.0", "Xteink", "This was tested on a reader"]);
        assert!(!asked.contains("holds inkswitch"), "{out}");
        assert_eq!((count(&log, "write-flash"), count(&log, "hard-reset")), (1, 1), "{log:#?}");
        let write = log.iter().position(|l| l.contains("write-flash")).unwrap();
        assert!(log[write].contains(" keep 0x0 ") && log[write + 1].contains("verify-flash"), "{log:#?}");
        let note = fs::read_to_string(format!("{}.install", it.file)).unwrap();
        assert!(note.starts_with("2026-12-28 installed\n") && note.trim_end().ends_with("restored"), "{note}");

        let (end, out, log) = it.restore("");
        assert_eq!((end, count(&log, "write-flash")), (End::Success, 0), "{out}");
        has(&out, &["is as the backup has it"]);
    }
}

/// The only way on for a reader with the table of another build. `backup` works there too, for what came since.
#[test]
fn a_reader_with_another_builds_table() {
    let mut now = Reader::installed();
    now.put(0x8000, &support::earlier_table());
    let mut it = Try::new(&Reader::as_sold(), &now);
    let (end, out, _) = it.bench.check(&[port("/dev/reader")], &[]);
    assert_eq!(end, End::Refusal, "{out}");
    has(&out, &["another build of inkswitch", "restore the backup from before that install, then install again"]);
    let since = it.bench.folder.join("since.bin").to_str().unwrap().to_owned();
    assert_eq!(it.bench.run("backup", &[port("/dev/reader")], &[&since]).0, End::Success);
    assert!(fs::read(since).unwrap() == now.flash);
    assert_eq!(it.restore("yes\n").0, End::Success);
    assert!(it.flash() == it.backup);
}

#[test]
fn no_note_where_no_install_began() {
    let mut it = Try::new(&Reader::as_sold(), &Reader::installed());
    assert_eq!(it.restore("yes\n").0, End::Success);
    assert!(!fs::exists(format!("{}.install", it.file)).unwrap());
}

#[test]
fn a_backup_that_holds_inkswitch_says_so() {
    let mut it = Try::new(&Reader::installed(), &Reader::as_sold());
    let (end, out, _) = it.restore("yes\n");
    assert_eq!(end, End::Success, "{out}");
    has(&out, &["This backup holds inkswitch"]);
}

#[test]
fn nothing_is_written_without_a_yes() {
    for typed in ["", "y\n", "no\n", "\n"] {
        let mut it = Try::new(&Reader::as_sold(), &damaged());
        let (end, out, log) = it.restore(typed);
        assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{typed:?}: {out}");
        assert!(it.flash() == damaged().flash);
        has(&out, &["Nothing was written"]);
    }
}

#[test]
fn every_refusal_writes_nothing() {
    type Change = fn(&mut Try);
    let cases: [(Change, &str); 4] = [
        (|t| fs::remove_file(&t.file).unwrap(), "cannot be read"),
        (|t| fs::remove_file(format!("{}.toml", t.file)).unwrap(), "does not pass"),
        (
            |t| {
                let mut bytes = fs::read(&t.file).unwrap();
                bytes[0x2_0000] ^= 1;
                fs::write(&t.file, bytes).unwrap();
            },
            "does not pass",
        ),
        (
            |t| {
                let name = format!("{}.toml", t.file);
                let text = fs::read_to_string(&name).unwrap().replace("1a:2b:3c:4d:5e:6f", "1a:2b:3c:4d:5e:70");
                fs::write(name, text).unwrap();
            },
            "from another reader",
        ),
    ];
    for (change, why) in cases {
        let mut it = Try::new(&Reader::as_sold(), &damaged());
        change(&mut it);
        let (end, out, log) = it.restore("yes\n");
        assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{why}: {out}");
        assert!(it.flash() == damaged().flash, "{why}");
        has(&out, &[why]);
    }
    let mut locked = Try::new(&Reader::as_sold(), &damaged()).say("flags", "0x00000001");
    let (end, out, log) = locked.restore("yes\n");
    assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{out}");
    has(&out, &["the reader is locked"]);
}

#[test]
fn a_restore_that_was_cut_runs_again() {
    for how in ["before", "middle", "after", "wrong"] {
        let mut it = Try::new(&Reader::as_sold(), &Reader::installed()).say("cut", &format!("1 {how}"));
        let (end, out, log) = it.restore("yes\n");
        assert_eq!((end, count(&log, "write-flash"), count(&log, "hard-reset")), (End::Failure, 1, 0), "{how}: {out}");
        has(&out, &["should be in download mode", "inkswitch restore '", "write-flash --flash-mode keep", "safe"]);
        it = it.say("cut", "0 ");
        let (end, out, _) = it.restore("yes\n");
        assert_eq!(end, End::Success, "{how}: {out}");
        assert!(it.flash() == it.backup, "{how}");
    }
}

/// The question may stand there for hours. The reader that answers after it has to be the one from before.
#[test]
fn another_reader_after_the_yes() {
    let mut it = Try::new(&Reader::as_sold(), &damaged());
    let (_, _, log) = it.restore("yes\n");
    let look = last_look(&log).to_string();
    let mut it = Try::new(&Reader::as_sold(), &damaged()).say("swap", &look);
    let (end, out, log) = it.restore("yes\n");
    assert!(out.contains("Type yes"), "{out}");
    assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{out}");
    has(&out, &["from another reader", "Nothing was written"]);
}

/// esptool reads the backup's own file, so what it wrote is only known if that did not change.
#[test]
fn a_backup_that_changes_after_its_check() {
    let mut it = Try::new(&Reader::as_sold(), &damaged());
    let (_, _, log) = it.restore("yes\n");
    let looks = log.iter().take_while(|l| !l.contains("write-flash")).filter(|l| l.contains("flash-id")).count();
    let cases = [
        (format!("{looks} flash-id"), End::Refusal, 0, "changed while the question was open"),
        ("1 write-flash".to_owned(), End::Failure, 1, "changed while it was written"),
    ];
    for (when, want, writes, why) in cases {
        let mut it = Try::new(&Reader::as_sold(), &damaged());
        let changes = format!("{when} {}", it.file);
        it = it.say("changes", &changes);
        let (end, out, log) = it.restore("yes\n");
        assert_eq!((end, count(&log, "write-flash")), (want, writes), "{out}");
        has(&out, &[why]);
    }
}

/// The reader on the cable, with its own backup, and the backup of another one.
struct Two {
    it: Try,
    other: String,
    theirs: Vec<u8>,
}

impl Two {
    fn new(now: &Reader) -> Self {
        let mut theirs = Reader::as_sold();
        theirs.put(0x9000, b"what another reader keeps");
        // Both are read from the one stand-in, so the address in one of the descriptions is changed.
        let mut it = Try::new(&theirs, now);
        let other = std::mem::replace(&mut it.file, it.bench.folder.join("own.bin").to_str().unwrap().to_owned());
        change(&other, "1a:2b:3c:4d:5e:6f", "1a:2b:3c:4d:5e:70");
        let (end, out, _) = it.bench.run("backup", &[port("/dev/reader")], &[&it.file]);
        assert_eq!(end, End::Success, "{out}");
        it.backup.clone_from(&now.flash);
        Self { it, other, theirs: theirs.flash }
    }

    fn restore(&mut self, typed: &str) -> (End, String, Vec<String>) {
        typed.clone_into(&mut self.it.bench.typed);
        let _ = fs::remove_file(self.it.bench.folder.join("log"));
        let more = [self.other.as_str(), "--other-reader", "--backup", &self.it.file];
        self.it.bench.run("restore", &[port("/dev/reader")], &more)
    }
}

fn change(backup: &str, from: &str, to: &str) {
    let name = format!("{backup}.toml");
    let text = fs::read_to_string(&name).unwrap();
    assert!(text.contains(from), "{text}");
    fs::write(name, text.replace(from, to)).unwrap();
}

#[test]
fn the_backup_of_another_reader() {
    let mut two = Two::new(&Reader::installed());
    for file in [&two.it.file, &two.other] {
        fs::write(format!("{file}.install"), "2026-12-28 installed\n").unwrap();
    }
    let (end, out, log) = two.restore("no\n");
    assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{out}");

    let (end, out, log) = two.restore("yes\n");
    assert_eq!((end, count(&log, "write-flash")), (End::Success, 1), "{out}");
    assert!(two.it.flash() == two.theirs);
    let asked = &out[..out.find("Type yes").unwrap()];
    has(
        asked,
        &["FROM ANOTHER READER", "networks and passwords", "sign-in", "The card stays", "make a new backup of it"],
    );
    has(asked, &["This brings it back:", "own.bin", "tested on an emulated reader"]);
    assert!(!asked.contains("not as that backup has it") && !asked.contains("tested on a reader"), "{asked}");
    assert!(!out.contains("5e:6f") && !out.contains("5e:70"), "an address is shown: {out}");
    let note = |file: &str| fs::read_to_string(format!("{file}.install")).unwrap();
    assert!(note(&two.it.file).trim_end().ends_with("the backup of another reader was written"));
    assert_eq!(note(&two.other), "2026-12-28 installed\n");

    // And back, with the reader's own backup alone.
    assert_eq!(two.it.restore("yes\n").0, End::Success);
    assert!(two.it.flash() == Reader::installed().flash);
}

/// Without the option, and without a backup of the reader that would lose everything, nothing is written.
#[test]
fn another_reader_needs_its_own_backup() {
    type Change = fn(&mut Two);
    let cases: [(Change, &str); 7] = [
        (|t| fs::remove_file(&t.it.file).unwrap(), "cannot be read"),
        (|t| change(&t.it.file, "sha256 = \"", "sha256 = \"0"), "does not pass"),
        // The backup of a third reader protects nothing here.
        (|t| change(&t.it.file, "5e:6f", "5e:71"), "is not a backup of this reader"),
        (|t| change(&t.it.file, "5e:6f", "5e:70"), "both backups are from the same reader"),
        (|t| change(&t.other, "v0.2", "v0.1"), "another revision of the chip"),
        (|t| change(&t.other, "ESP32-S3", "ESP32"), "another chip"),
        (|t| t.it.file.clone_from(&t.other), "both backups are from the same reader"),
    ];
    for (change, why) in cases {
        let mut two = Two::new(&Reader::installed());
        change(&mut two);
        let (end, out, log) = two.restore("yes\n");
        assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{why}: {out}");
        assert!(two.it.flash() == Reader::installed().flash, "{why}");
        has(&out, &[why]);
    }
    let two = Two::new(&Reader::installed());
    for more in [
        vec![two.other.as_str(), "--other-reader"],
        vec![&two.other, "--backup", &two.it.file],
        vec![&two.other, "--other-reader", "--other-reader", "--backup", &two.it.file],
    ] {
        let (end, out, _) = two.it.bench.run("restore", &[port("/dev/reader")], &more);
        assert_eq!(end, End::Failure, "{out}");
        has(&out, &["usage:"]);
    }
    let (end, out, _) = two.it.bench.run("check", &[port("/dev/reader")], &["--other-reader"]);
    assert_eq!(end, End::Failure, "{out}");
    assert!(two.it.flash() == Reader::installed().flash);
}

#[test]
fn a_restore_to_another_reader_that_was_cut_runs_again() {
    let mut two = Two::new(&Reader::installed());
    two.it = two.it.say("cut", "1 middle");
    let (end, out, _) = two.restore("yes\n");
    assert_eq!(end, End::Failure, "{out}");
    has(&out, &["--other-reader --backup '", "safe"]);
    two.it = two.it.say("cut", "0 ");
    let (end, out, _) = two.restore("yes\n");
    assert_eq!(end, End::Success, "{out}");
    has(&out, &["not as that backup has it any more", "go on with the old one"]);
    assert!(two.it.flash() == two.theirs);
}
