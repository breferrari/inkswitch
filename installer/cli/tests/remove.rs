//! `inkswitch remove`, against the stand-in, which writes to a file. No test here can reach a reader.
#![cfg(all(unix, feature = "install"))]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod bench;
#[path = "../../core/tests/support/mod.rs"]
mod support;

use std::fs;

use bench::{has, last_look, port, Bench};
use inkswitch::End;
use support::made::{images, installed};
use support::Reader;

const YES: &str = "yes\n";

struct Try {
    bench: Bench,
    file: String,
    originals: String,
    keep: &'static str,
    sold: Vec<u8>,
}

impl Try {
    /// A reader with two firmwares and inkswitch, and the originals from before the install.
    fn new(keep: &'static str, chosen: u32) -> Self {
        let (sold, now) = installed([true, true], chosen);
        let mut reader = Reader::as_sold();
        reader.flash.clone_from(&sold);
        let bench = Bench::new(&reader);
        let path = |name: &str| bench.folder.join(name).to_str().unwrap().to_owned();
        let (file, originals) = (path("new.bin"), path("old.bin"));
        // The whole backup from before the install stands for the originals here, and the small file does below.
        let (end, out, _) = bench.run("backup", &[port("/dev/reader")], &[&originals]);
        assert_eq!(end, End::Success, "{out}");
        fs::write(bench.folder.join("flash"), &now).unwrap();
        Self { bench, file, originals, keep, sold }
    }

    fn say(mut self, key: &str, value: &str) -> Self {
        self.bench = self.bench.say(key, value);
        self
    }

    fn remove(&mut self, typed: &str) -> (End, String, Vec<String>) {
        typed.clone_into(&mut self.bench.typed);
        let _ = fs::remove_file(self.bench.folder.join("log"));
        let args = ["--keep", self.keep, "--backup", &self.file, "--originals", &self.originals];
        self.bench.run("remove", &[port("/dev/reader")], &args)
    }

    fn flash(&self) -> Vec<u8> {
        fs::read(self.bench.folder.join("flash")).unwrap()
    }

    fn put(&self, flash: &[u8]) {
        fs::write(self.bench.folder.join("flash"), flash).unwrap();
    }

    /// The original loader and table, the kept firmware in the first slot, and nothing of inkswitch.
    fn is_removed(&self) -> bool {
        let flash = self.flash();
        flash[..0x9000] == self.sold[..0x9000]
            && flash[0x1_0000..].starts_with(&images()[usize::from(self.keep == "2")])
            && flash[0xF5_0000..0xFD_0000].iter().all(|b| *b == 0xFF)
            && flash[0x9000..0xE000] == self.sold[0x9000..0xE000]
            && flash[0xFD_0000..] == self.sold[0xFD_0000..]
    }
}

fn count(log: &[String], command: &str) -> usize {
    log.iter().filter(|l| l.contains(command)).count()
}

#[test]
fn a_removal() {
    for (keep, stays, goes) in [
        ("1", "\"One\", in the first", "\"Two\", in the second"),
        ("2", "\"Two\", in the second", "\"One\", in the first"),
    ] {
        let mut it = Try::new(keep, 0);
        let before = it.flash();
        let (end, out, log) = it.remove(YES);
        assert_eq!(end, End::Success, "{out}");
        assert!(it.is_removed());
        let asked = &out[..out.find("Type yes").unwrap()];
        has(asked, &[&format!("{stays} slot, stays"), &format!("{goes} slot, goes"), "only in the new backup"]);
        has(
            asked,
            &[
                "Nobody has tried this on a reader yet",
                "does not start",
                "inkswitch restore '",
                "write-flash --flash-mode keep",
            ],
        );
        assert!(fs::read(&it.file).unwrap() == before, "the new backup is not the reader as it was");
        assert!(
            log.iter().position(|l| l.contains("read-flash 0x0 0x1000000"))
                < log.iter().position(|l| l.contains("write-flash"))
        );
        assert_eq!(count(&log, "hard-reset"), 1);
        assert!(log.last().unwrap().contains("hard-reset"));
        let note = fs::read_to_string(format!("{}.remove", it.file)).unwrap();
        assert!(note.trim_end().ends_with("removed") && !note.contains("1a:2b") && !note.contains("One"), "{note}");

        let (_, checked, _) = it.bench.check(&[port("/dev/reader")], &[]);
        has(&checked, &["inkswitch:  not installed", "Partitions: as it is sold"]);
        let (end, out, log) = it.remove(YES);
        assert_eq!((end, count(&log, "write-flash")), (End::Success, 0), "{out}");
        has(&out, &["removed already"]);
    }
}

#[test]
fn nothing_is_written_without_a_yes() {
    for typed in ["", "y\n", "no\n"] {
        let mut it = Try::new("1", 0);
        let before = it.flash();
        let (end, out, log) = it.remove(typed);
        assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{typed:?}: {out}");
        assert!(it.flash() == before && !fs::exists(format!("{}.remove", it.file)).unwrap());
        has(&out, &["Nothing was written", "needs a new name"]);
        // The backup is somebody's now, and no run writes over it.
        let made = fs::read(&it.file).unwrap();
        let (end, out, log) = it.remove(YES);
        assert_eq!((end, log.len()), (End::Refusal, 0), "{out}");
        assert!(fs::read(&it.file).unwrap() == made);
    }
}

/// Each write fails in turn, in four ways. The same command goes on, and makes no second backup.
fn cut_everywhere(keep: &'static str, chosen: u32) {
    let mut clean = Try::new(keep, chosen);
    let (_, _, log) = clean.remove(YES);
    let want = clean.flash();
    std::thread::scope(|threads| {
        for how in ["before", "middle", "after", "wrong"] {
            let (want, writes) = (&want, count(&log, "write-flash"));
            threads.spawn(move || {
                for number in 1..=writes {
                    let mut it = Try::new(keep, chosen).say("cut", &format!("{number} {how}"));
                    let (end, out, log) = it.remove(YES);
                    assert_eq!((end, count(&log, "write-flash")), (End::Failure, number), "{number} {how}: {out}");
                    assert_eq!(count(&log, "hard-reset"), 0);
                    has(&out, &["should be in download mode", "inkswitch remove --keep", "inkswitch restore '"]);
                    let made = fs::read(&it.file).unwrap();
                    it = it.say("cut", "0 ");
                    let (end, out, log) = it.remove(YES);
                    assert_eq!(
                        (end, count(&log, "read-flash 0x0 0x1000000")),
                        (End::Success, 0),
                        "{number} {how}: {out}"
                    );
                    assert!(
                        !out.contains("A removal was cut off here") || out.contains("the firmware named above stays")
                    );
                    assert!(it.flash() == *want && it.is_removed(), "{number} {how}");
                    assert!(fs::read(&it.file).unwrap() == made, "the good backup was replaced");
                }
            });
        }
    });
}

#[test]
fn a_cut_that_keeps_the_first() {
    cut_everywhere("1", 1);
}

#[test]
fn a_cut_that_keeps_the_second() {
    cut_everywhere("2", 0);
}

#[test]
fn another_firmware_was_chosen_in_the_middle() {
    let mut it = Try::new("2", 1).say("cut", "1 before");
    assert_eq!(it.remove(YES).0, End::Failure);
    let mut flash = it.flash();
    flash[0x1_0000 + 200] ^= 1;
    flash[0x7B_0000 + 200] ^= 1;
    it.put(&flash);
    let (end, out, log) = it.remove(YES);
    assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{out}");
    has(&out, &["inkswitch is whole on it", "a new name for the backup"]);
}

#[test]
fn every_refusal_writes_nothing() {
    type Change = fn(&mut Try);
    let cases: [(Change, &str); 8] = [
        (|t| fs::remove_file(&t.originals).unwrap(), "cannot be read"),
        (|t| fs::write(&t.file, "mine").unwrap(), "never overwrites"),
        (|t| t.put(&t.sold), "partition table is not on this reader"),
        (
            |t| {
                let mut flash = t.flash();
                flash[0x8000..0x8C00].copy_from_slice(&support::earlier_table());
                t.put(&flash);
            },
            "another build of inkswitch",
        ),
        (
            |t| {
                let mut flash = t.flash();
                flash[0x7B_0000 + 5000] ^= 1;
                t.put(&flash);
                t.keep = "2";
            },
            "holds no whole firmware",
        ),
        (
            |t| {
                let mut flash = t.flash();
                flash[0x8000..0x8C00].fill(0);
                t.put(&flash);
            },
            "the partition table is damaged",
        ),
        (
            |t| {
                let name = format!("{}.toml", t.originals);
                let text = fs::read_to_string(&name).unwrap().replace("1a:2b:3c:4d:5e:6f", "1a:2b:3c:4d:5e:70");
                fs::write(name, text).unwrap();
            },
            "originals are from another reader",
        ),
        (
            |t| {
                // A backup with inkswitch in it.
                let other = t.bench.folder.join("ours.bin").to_str().unwrap().to_owned();
                assert_eq!(t.bench.run("backup", &[port("/dev/reader")], &[&other]).0, End::Success);
                t.originals = other;
            },
            "originals are not the loader and the table",
        ),
    ];
    for (change, why) in cases {
        let mut it = Try::new("1", 0);
        change(&mut it);
        let before = it.flash();
        let (end, out, log) = it.remove(YES);
        assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{why}: {out}");
        assert!(it.flash() == before, "{why}");
        has(&out, &[why]);
    }
    let mut it = Try::new("3", 0);
    assert_eq!(it.remove(YES).0, End::Failure, "there is no third slot");
}

/// The question may stand there for hours. The reader that answers after it has to be the one from before.
#[test]
fn another_reader_after_the_yes() {
    let mut it = Try::new("1", 0);
    let (_, _, log) = it.remove(YES);
    let look = last_look(&log).to_string();
    let mut it = Try::new("1", 0).say("swap", &look);
    let (end, out, log) = it.remove(YES);
    assert!(out.contains("Type yes"), "{out}");
    assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{out}");
    has(&out, &["from another reader", "Nothing was written"]);
}

/// Once the second slot is emptied, only the first one starts. So it is looked at right before that.
#[test]
fn a_first_slot_that_changed_keeps_the_second() {
    // The first two writes let the first slot start.
    let mut it = Try::new("1", 1).say("rot", "2 0x10100");
    let (end, out, log) = it.remove(YES);
    assert_eq!((end, count(&log, "write-flash")), (End::Failure, 2), "{out}");
    has(&out, &["Stopped at 3 of", "has to be whole now"]);
    assert!(it.flash()[0x7B_0000..].starts_with(&images()[1]), "the last whole firmware is gone");
}
