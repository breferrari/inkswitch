//! `inkswitch restore`, against the stand-in, which writes to a file. No test here can reach a reader.
#![cfg(unix)]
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
        assert_eq!((count(&log, "write-flash"), count(&log, "watchdog-reset")), (1, 1), "{log:#?}");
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

/// The way back must not wait for what it does not ask. A reader that does not start, and whose revisions cannot be read,
/// gets its own backup. Another reader's is refused, because its firmwares might not start here.
#[cfg(feature = "untried")]
#[test]
fn a_reader_whose_revisions_cannot_be_read() {
    for word in ["0x60007040", "0x60007050", "0x6000706c"] {
        let mut it = Try::new(&Reader::as_sold(), &damaged()).say(word, "unknown");
        let (end, out, _) = it.restore("yes\n");
        assert_eq!(end, End::Success, "{word}: {out}");
        assert!(it.flash() == it.backup);

        let mut two = Two::new(&Reader::installed()).say(word, "unknown");
        let (end, out, log) = two.restore("yes\n");
        assert_eq!((end, count(&log, "write-flash"), count(&log, "0x1000000")), (End::Refusal, 0, 0), "{word}: {out}");
        has(&out, &["the revision of the reader's chip or of its fuses is not known"]);
    }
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
        assert_eq!(
            (end, count(&log, "write-flash"), count(&log, "watchdog-reset")),
            (End::Failure, 1, 0),
            "{how}: {out}"
        );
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
    has(&out, &["another reader is connected now", "Nothing was written"]);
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

#[cfg(feature = "untried")]
/// The reader on the cable, a new name for its own backup, and the backup of another one.
struct Two {
    it: Try,
    other: String,
    theirs: Vec<u8>,
}

#[cfg(feature = "untried")]
impl Two {
    fn new(now: &Reader) -> Self {
        let mut theirs = Reader::as_sold();
        theirs.put(0x9000, b"what another reader keeps");
        // Both are read from the one stand-in, so the address in one of the descriptions is changed.
        let mut it = Try::new(&theirs, now);
        let other = std::mem::replace(&mut it.file, it.bench.folder.join("own.bin").to_str().unwrap().to_owned());
        change(&other, "1a:2b:3c:4d:5e:6f", "1a:2b:3c:4d:5e:70");
        it.backup.clone_from(&now.flash);
        Self { it, other, theirs: theirs.flash }
    }

    fn restore(&mut self, typed: &str) -> (End, String, Vec<String>) {
        typed.clone_into(&mut self.it.bench.typed);
        let _ = fs::remove_file(self.it.bench.folder.join("log"));
        let more = [self.other.as_str(), "--other-reader", "--backup", &self.it.file];
        self.it.bench.run("restore", &[port("/dev/reader")], &more)
    }

    fn say(mut self, key: &str, value: &str) -> Self {
        self.it = self.it.say(key, value);
        self
    }

    fn note(&self) -> String {
        fs::read_to_string(format!("{}.other-reader", self.it.file)).unwrap()
    }
}

#[cfg(feature = "untried")]
fn change(backup: &str, from: &str, to: &str) {
    let name = format!("{backup}.toml");
    let text = fs::read_to_string(&name).unwrap();
    assert!(text.contains(from), "{text}");
    fs::write(name, text.replace(from, to)).unwrap();
}

#[cfg(feature = "untried")]
#[test]
fn the_backup_of_another_reader() {
    let mut two = Two::new(&Reader::installed());
    fs::write(format!("{}.install", two.other), "2026-12-28 installed\n").unwrap();
    let (end, out, log) = two.restore("yes\n");
    assert_eq!((end, count(&log, "write-flash")), (End::Success, 1), "{out}");
    assert!(two.it.flash() == two.theirs);
    assert!(fs::read(&two.it.file).unwrap() == two.it.backup, "the backup is not the reader as it was");
    let at = |what: &str| log.iter().position(|l| l.contains(what)).unwrap();
    assert!(at("read-flash 0x0 0x1000000") < at("write-flash"));
    let asked = &out[..out.find("Type yes").unwrap()];
    has(
        asked,
        &["FROM ANOTHER READER", "networks and passwords", "sign-in", "The card stays", "make a new backup of it"],
    );
    has(asked, &["This brings it back:", "own.bin", "different", "screens", "tested on an emulated reader"]);
    assert!(!asked.contains("was cut off here") && !asked.contains("tested on a reader"), "{asked}");
    assert!(!out.contains("5e:6f") && !out.contains("5e:70"), "an address is shown: {out}");
    assert!(two.note().trim_end().ends_with("written") && !two.note().contains("1a:2b"));
    let theirs = fs::read_to_string(format!("{}.install", two.other)).unwrap();
    assert_eq!(theirs, "2026-12-28 installed\n");

    // Once more, with the same backup and with a new name for one: nothing to do, and no backup for nothing.
    for ending in ["", "2"] {
        two.it.file.push_str(ending);
        let (end, out, log) = two.restore("yes\n");
        assert_eq!((end, count(&log, "write-flash"), count(&log, "0x1000000")), (End::Success, 0, 0), "{out}");
    }
    assert!(!fs::exists(&two.it.file).unwrap());
    two.it.file.pop();

    // And back, with the reader's own backup alone.
    assert_eq!(two.it.restore("yes\n").0, End::Success);
    assert!(two.it.flash() == Reader::installed().flash);
    assert!(two.note().trim_end().ends_with("restored"));

    // The reader is used after that, so this backup does not have all of it any more.
    let mut used = two.it.flash();
    used[0x9000..0x9010].fill(0x33);
    fs::write(two.it.bench.folder.join("flash"), &used).unwrap();
    let (end, out, log) = two.restore("yes\n");
    assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{out}");
    has(&out, &["no restore was cut off", "a new name for the backup"]);
    assert!(two.it.flash() == used);
}

#[cfg(feature = "untried")]
#[test]
fn another_reader_without_a_yes() {
    let mut two = Two::new(&Reader::installed());
    let (end, out, log) = two.restore("no\n");
    assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{out}");
    has(&out, &["The backup stays", "needs a new name"]);
    let (end, out, log) = two.restore("yes\n");
    assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{out}");
    has(&out, &["never overwrites"]);
    assert!(two.it.flash() == Reader::installed().flash);
}

/// Without the option, or for a reader of another kind, nothing is written.
#[cfg(feature = "untried")]
#[test]
fn another_reader_that_is_refused() {
    type Change = fn(&mut Two);
    let cases: [(Change, &str); 5] = [
        (|t| fs::write(&t.it.file, "somebody's").unwrap(), "never overwrites"),
        (|t| change(&t.other, "5e:70", "5e:6f"), "from this reader itself"),
        (|t| change(&t.other, "ESP32-S3", "ESP32"), "another chip"),
        (|t| change(&t.other, "sha256 = \"", "sha256 = \"0"), "does not pass"),
        // Nothing on it tells the model, and there is no backup from before.
        (|t| fs::write(t.it.bench.folder.join("flash"), damaged().flash).unwrap(), "does not tell the model"),
    ];
    for (change, why) in cases {
        let mut two = Two::new(&Reader::installed());
        change(&mut two);
        let before = two.it.flash();
        let (end, out, log) = two.restore("yes\n");
        assert_eq!((end, count(&log, "write-flash"), count(&log, "0x1000000")), (End::Refusal, 0, 0), "{why}: {out}");
        assert!(two.it.flash() == before, "{why}");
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

/// The same command goes on with the backup that the first run made, also if the reader tells nothing any more.
#[cfg(feature = "untried")]
#[test]
fn a_restore_to_another_reader_that_was_cut_runs_again() {
    for damage in [false, true] {
        let mut two = Two::new(&Reader::installed()).say("cut", "1 middle");
        let (end, out, _) = two.restore("yes\n");
        assert_eq!(end, End::Failure, "{out}");
        has(&out, &["--other-reader --backup '", "safe"]);
        assert!(two.note().trim_end().ends_with("begins"));
        if damage {
            let mut flash = two.it.flash();
            flash[..0x9000].fill(0xFF);
            fs::write(two.it.bench.folder.join("flash"), flash).unwrap();
        }
        two = two.say("cut", "0 ");
        let (end, out, log) = two.restore("yes\n");
        assert_eq!((end, count(&log, "0x1000000")), (End::Success, 0), "{out}");
        has(&out, &["was cut off here", "with a new name for its backup"]);
        // An owner who used the reader in between has to see this before all the rest.
        let at = |what: &str| out.find(what).unwrap();
        assert!(at("with a new name for its backup") < at("This would write the whole backup"), "{out}");
        assert!(two.it.flash() == two.theirs);
        assert!(fs::read(&two.it.file).unwrap() == two.it.backup, "the good backup was replaced");
    }
}

/// A run that ended after its write and before its note was no cut. The next run finds that out, so the backup cannot
/// later be taken for that of a cut, when the reader was used.
#[cfg(feature = "untried")]
#[test]
fn a_note_that_was_not_written_is_made_up() {
    let mut two = Two::new(&Reader::installed());
    assert_eq!(two.restore("yes\n").0, End::Success);
    let name = format!("{}.other-reader", two.it.file);
    let begun = two.note().trim_end().rsplit_once('\n').unwrap().0.to_owned();
    fs::write(&name, begun + "\n").unwrap();
    assert!(two.note().trim_end().ends_with("begins"));
    let (end, out, log) = two.restore("yes\n");
    assert_eq!((end, count(&log, "write-flash")), (End::Success, 0), "{out}");
    assert!(two.note().trim_end().ends_with("written"));

    let mut used = two.it.flash();
    used[0x9000..0x9010].fill(0x33);
    fs::write(two.it.bench.folder.join("flash"), &used).unwrap();
    let (end, out, log) = two.restore("yes\n");
    assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{out}");
    has(&out, &["no restore was cut off"]);
}

/// The backup of a cut run is that of one reader. Another one on the cable is not protected by it.
#[cfg(feature = "untried")]
#[test]
fn a_third_reader_after_a_cut() {
    let mut two = Two::new(&Reader::installed()).say("cut", "1 middle");
    assert_eq!(two.restore("yes\n").0, End::Failure);
    change(&two.it.file, "5e:6f", "5e:71");
    let before = two.it.flash();
    two = two.say("cut", "0 ");
    let (end, out, log) = two.restore("yes\n");
    assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{out}");
    has(&out, &["from another reader than the one that is connected", "a new name"]);
    assert!(two.it.flash() == before);
}
