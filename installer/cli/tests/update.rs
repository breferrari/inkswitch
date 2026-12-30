//! `inkswitch update`, against the stand-in, which writes to a file. No test here can reach a reader.
#![cfg(unix)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod bench;
#[path = "../../core/tests/support/mod.rs"]
mod support;

use std::fs;

use bench::{has, last_look, port, Bench};
use inkswitch::End;
use inkswitch_core::install::Built;
use support::made::{built, firmware_of, installed, newer};
use support::Reader;

const YES: &str = "yes\n";
const MENU: usize = 0xF5_0000;

struct Try {
    bench: Bench,
    file: String,
    build: String,
    before: Vec<u8>,
    sold: Vec<u8>,
}

impl Try {
    /// A reader with two firmwares and inkswitch, and a folder with a build after that one.
    fn new() -> Self {
        let (sold, before) = installed([true, true], 1);
        let mut reader = Reader::as_sold();
        reader.flash.clone_from(&before);
        let bench = Bench::new(&reader);
        let path = |name: &str| bench.folder.join(name).to_str().unwrap().to_owned();
        let (file, build) = (path("new.bin"), path("build"));
        fs::create_dir(&build).unwrap();
        let it = Self { bench, file, build, before, sold };
        it.has_build(&newer());
        it
    }

    fn has_build(&self, built: &Built) {
        fs::write(format!("{}/bootloader.bin", self.build), &built.loader).unwrap();
        fs::write(format!("{}/inkswitch_menu.bin", self.build), &built.menu).unwrap();
    }

    fn say(mut self, key: &str, value: &str) -> Self {
        self.bench = self.bench.say(key, value);
        self
    }

    fn update(&mut self, typed: &str) -> (End, String, Vec<String>) {
        typed.clone_into(&mut self.bench.typed);
        let _ = fs::remove_file(self.bench.folder.join("log"));
        self.bench.run("update", &[port("/dev/reader")], &["--build", &self.build, "--backup", &self.file])
    }

    fn flash(&self) -> Vec<u8> {
        fs::read(self.bench.folder.join("flash")).unwrap()
    }

    fn change(&self, change: impl Fn(&mut Vec<u8>)) {
        let mut flash = self.flash();
        change(&mut flash);
        fs::write(self.bench.folder.join("flash"), flash).unwrap();
    }

    /// The new parts are there, and every other byte is as it was.
    fn is_updated(&self) -> bool {
        let (flash, Built { loader, menu }) = (self.flash(), newer());
        flash.starts_with(&loader)
            && flash[MENU..].starts_with(&menu)
            && flash[0x8000..MENU] == self.before[0x8000..MENU]
            && flash[0xFC_E000..] == self.before[0xFC_E000..]
    }
}

fn count(log: &[String], command: &str) -> usize {
    log.iter().filter(|l| l.contains(command)).count()
}

#[test]
fn an_update() {
    let mut it = Try::new();
    let (end, out, log) = it.update(YES);
    assert_eq!(end, End::Success, "{out}");
    assert!(it.is_updated());
    let asked = &out[..out.find("Type yes").unwrap()];
    has(
        asked,
        &["The menu app is replaced", "The loader is replaced", "stay as they are", "worked on one real reader"],
    );
    assert!(!out.contains("damaged"), "{out}");
    has(asked, &["does not start", "inkswitch restore '", "write-flash --flash-mode keep"]);
    assert!(fs::read(&it.file).unwrap() == it.before, "the new backup is not the reader as it was");
    let at = |what: &str| log.iter().position(|l| l.contains(what)).unwrap();
    assert!(at("read-flash 0x0 0x1000000") < at("write-flash"));
    assert!(log.last().unwrap().contains("watchdog-reset") && count(&log, "watchdog-reset") == 1);
    let note = fs::read_to_string(format!("{}.update", it.file)).unwrap();
    assert!(note.trim_end().ends_with("updated") && !note.contains("1a:2b"), "{note}");

    // With the same backup, and with a new name for one.
    for file in [it.file.clone(), format!("{}2", it.file)] {
        it.file.clone_from(&file);
        let (end, out, log) = it.update(YES);
        assert_eq!((end, count(&log, "write-flash"), count(&log, "0x1000000")), (End::Success, 0, 0), "{out}");
        has(&out, &["on the reader already"]);
    }
    assert!(!fs::exists(&it.file).unwrap(), "a backup was made for nothing");

    // Back to the build from before.
    it.has_build(&built());
    let (end, out, _) = it.update(YES);
    assert_eq!(end, End::Success, "{out}");
    assert!(it.flash() == it.before);
}

#[test]
fn only_the_part_that_differs_is_written() {
    let mut it = Try::new();
    it.has_build(&Built { menu: built().menu, ..newer() });
    let (end, out, log) = it.update(YES);
    assert_eq!((end, count(&log, "write-flash")), (End::Success, 1), "{out}");
    has(&out, &["The menu app is that of the build already", "The loader is replaced"]);
}

#[test]
fn nothing_is_written_without_a_yes() {
    for typed in ["", "y\n", "no\n"] {
        let mut it = Try::new();
        let (end, out, log) = it.update(typed);
        assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{typed:?}: {out}");
        assert!(it.flash() == it.before && !fs::exists(format!("{}.update", it.file)).unwrap());
        has(&out, &["Nothing was written", "needs a new name"]);
    }
}

/// Each write fails in turn, in four ways, and a firmware runs in between. The same command goes on, and makes no second
/// backup.
#[test]
fn a_cut_everywhere() {
    std::thread::scope(|threads| {
        for how in ["before", "middle", "after", "wrong"] {
            threads.spawn(move || {
                for number in [1, 2] {
                    let mut it = Try::new().say("cut", &format!("{number} {how}"));
                    let (end, out, log) = it.update(YES);
                    assert_eq!((end, count(&log, "write-flash")), (End::Failure, number), "{number} {how}: {out}");
                    assert_eq!(count(&log, "watchdog-reset"), 0);
                    has(&out, &["were not touched", "inkswitch update --build", "inkswitch restore '"]);
                    let reset =
                        if number == 1 { "starts a firmware, the one you used last" } else { "Reset does not help" };
                    has(&out[out.find("Stopped at").unwrap()..], &[reset]);
                    let made = fs::read(&it.file).unwrap();
                    it.change(|flash| flash[0x9000..0x9100].fill(0x33));
                    it.before[0x9000..0x9100].fill(0x33);
                    it = it.say("cut", "0 ");
                    let (end, out, log) = it.update(YES);
                    assert_eq!((end, count(&log, "0x1000000")), (End::Success, 0), "{number} {how}: {out}");
                    assert!(it.is_updated(), "{number} {how}");
                    assert!(fs::read(&it.file).unwrap() == made, "the good backup was replaced");
                }
            });
        }
    });
}

/// The backup of the first run is gone, so the next one is of a reader whose loader is damaged.
#[test]
fn a_cut_and_a_lost_backup() {
    let mut it = Try::new().say("cut", "2 middle");
    assert_eq!(it.update(YES).0, End::Failure);
    it.file.push('2');
    it = it.say("cut", "0 ");
    let (end, out, _) = it.update(YES);
    assert_eq!(end, End::Success, "{out}");
    has(&out, &["The menu app is that of the build already", "The loader was damaged when the backup was made"]);
    has(&out, &["does not bring back one that works", "Make a new one now"]);
    assert!(!out.contains("still starts") && !out.contains("this is the way back"), "{out}");
    assert!(it.is_updated());
}

#[test]
fn another_build_after_a_cut() {
    let mut it = Try::new().say("cut", "2 before");
    assert_eq!(it.update(YES).0, End::Failure);
    it.has_build(&Built { menu: built().menu, ..newer() });
    let (end, out, log) = it.say("cut", "0 ").update(YES);
    assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{out}");
    has(&out, &["another build than the one that was cut off", "a new name for the backup"]);
}

#[test]
fn every_refusal_writes_nothing() {
    type Change = fn(&mut Try);
    let cases: [(Change, &str); 6] = [
        (|t| fs::remove_file(format!("{}/bootloader.bin", t.build)).unwrap(), "cannot be read"),
        (|t| fs::write(&t.file, "mine").unwrap(), "never overwrites"),
        (|t| t.change(|flash| flash.clone_from(&t.sold)), "inkswitch is not on this reader"),
        (
            |t| t.change(|f| f[0x8000..0x8C00].copy_from_slice(&support::earlier_table())),
            "restore the backup from before",
        ),
        (|t| t.has_build(&Built { menu: newer().loader, ..newer() }), "this build of inkswitch is not whole"),
        (|t| t.change(|flash| flash[0x8000..0x8C00].fill(0)), "the partition table is damaged"),
    ];
    for (change, why) in cases {
        let mut it = Try::new();
        change(&mut it);
        let before = it.flash();
        let (end, out, log) = it.update(YES);
        assert_eq!((end, count(&log, "write-flash"), count(&log, "0x1000000")), (End::Refusal, 0, 0), "{why}: {out}");
        assert!(it.flash() == before, "{why}");
        has(&out, &[why]);
    }
}

/// The question may stand there for hours. The reader that answers after it has to be the one from before.
#[test]
fn another_reader_after_the_yes() {
    let mut it = Try::new();
    let (_, _, log) = it.update(YES);
    let mut it = Try::new().say("swap", &last_look(&log).to_string());
    let (end, out, log) = it.update(YES);
    assert!(out.contains("Type yes"), "{out}");
    assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{out}");
    has(&out, &["from another reader", "Nothing was written"]);
}

/// Where the slots are judged by the images, the owner reads how: they are left open, or marked for want of a name.
#[test]
fn how_the_slots_were_judged_is_said() {
    let one = "Both slots have a version of the same firmware, 'a_library'";
    for (project, said, marked) in [("a_library", one, false), ("arduino-lib-builder", "cannot tell whether", true)] {
        let mut it = Try::new();
        it.change(|flash| {
            flash[0x8000..0x8C00].copy_from_slice(&support::installed_table());
            let image = firmware_of(project, "1.1", 9000);
            flash[0x7B_0000..0x7B_0000 + image.len()].copy_from_slice(&image);
        });
        let (end, out, _) = it.update(YES);
        assert_eq!(end, End::Success, "{out}");
        has(&out, &[said]);
        assert_eq!(out.contains("Both slots are marked as read-only"), marked, "{out}");
        assert_eq!(it.flash()[0x8000..0x8C00] == support::installed_table()[..], !marked);
    }
}

/// Two firmwares from before the mark get it, also from the build that is there already. A cut in the table is mended by the
/// same command.
#[test]
fn two_firmwares_are_marked() {
    let old = || {
        let it = Try::new();
        it.change(|flash| flash[0x8000..0x8C00].copy_from_slice(&support::installed_table()));
        it
    };
    let mut it = old();
    it.has_build(&built());
    let (end, out, log) = it.update(YES);
    assert_eq!((end, count(&log, "write-flash")), (End::Success, 1), "{out}");
    has(
        &out,
        &[
            "Both slots are marked as read-only",
            "That was tried on an emulated reader, and not on a real one",
            "as the last step",
        ],
    );
    assert!(it.flash() == it.before, "more than the table differs from a reader that was marked at once");

    for (number, how) in [(1, "middle"), (2, "middle"), (3, "before"), (3, "middle"), (3, "wrong")] {
        let mut it = old().say("cut", &format!("{number} {how}"));
        let (end, out, _) = it.update(YES);
        assert_eq!((end, out.contains("Reset does not help")), (End::Failure, number > 1), "{number} {how}: {out}");
        it = it.say("cut", "0 ");
        let (end, out, log) = it.update(YES);
        assert_eq!((end, count(&log, "read-flash 0x0 0x1000000")), (End::Success, 0), "{number} {how}: {out}");
        assert!(it.is_updated(), "{number} {how}");
    }
}
