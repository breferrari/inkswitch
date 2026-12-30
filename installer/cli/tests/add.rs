//! `inkswitch add`, against the stand-in, which writes to a file. No test here can reach a reader.
#![cfg(unix)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod bench;
#[path = "../../core/tests/support/mod.rs"]
mod support;

use std::fs;

use bench::{has, last_look, port, Bench};
use inkswitch::End;
use support::made::{firmware, images, installed, seal};
use support::Reader;

const YES: &str = "yes\n";

struct Try {
    bench: Bench,
    file: String,
    image: String,
    more: Vec<&'static str>,
}

impl Try {
    /// A reader with inkswitch and two firmwares, the first one chosen, and a third one in a file.
    fn new(more: &[&'static str]) -> Self {
        let mut reader = Reader::as_sold();
        reader.flash = installed([true, true], 0).1;
        let bench = Bench::new(&reader);
        let path = |name: &str| bench.folder.join(name).to_str().unwrap().to_owned();
        let (file, image) = (path("new.bin"), path("it's three.bin"));
        fs::write(&image, firmware("three", 0x2_0000)).unwrap();
        Self { bench, file, image, more: more.to_vec() }
    }

    fn named() -> Self {
        Self::new(&["--name", "Three"])
    }

    fn say(mut self, key: &str, value: &str) -> Self {
        self.bench = self.bench.say(key, value);
        self
    }

    fn add(&mut self, typed: &str) -> (End, String, Vec<String>) {
        typed.clone_into(&mut self.bench.typed);
        let _ = fs::remove_file(self.bench.folder.join("log"));
        let args = [&[&self.image[..], "--backup", &self.file], &self.more[..]].concat();
        self.bench.run("add", &[port("/dev/reader")], &args)
    }

    fn flash(&self) -> Vec<u8> {
        fs::read(self.bench.folder.join("flash")).unwrap()
    }

    fn put(&self, flash: &[u8]) {
        fs::write(self.bench.folder.join("flash"), flash).unwrap();
    }
}

fn count(log: &[String], command: &str) -> usize {
    log.iter().filter(|l| l.contains(command)).count()
}

#[test]
fn an_addition() {
    let mut it = Try::new(&[]);
    let before = it.flash();
    let (end, out, log) = it.add("Three\nyes\n");
    assert_eq!(end, End::Success, "{out}");
    let asked = &out[..out.find("Type yes").unwrap()];
    has(
        asked,
        &[
            "A name for the new firmware",
            "Enter alone takes \"a_library\"",
            "\"Three\" goes into the second slot",
            "\"Two\", in the second slot, goes. After this it is only in the new backup",
            "\"One\", in the first slot, stays.\n  It is still the one that starts",
            "cannot tell whether the file was made for this reader",
            "One may change\nwhat the other saved, such as passwords",
            "This was tested on a reader",
            "inkswitch restore '",
            "write-flash --flash-mode keep",
        ],
    );
    for not in ["carries no hash", "No backup has", "No firmware was chosen"] {
        assert!(!asked.contains(not), "{not}");
    }
    assert!(fs::read(&it.file).unwrap() == before, "the new backup is not the reader as it was");
    let first = |what: &str| log.iter().position(|l| l.contains(what)).unwrap();
    assert!(first("read-flash 0x0 0x1000000") < first("write-flash"), "it wrote before there was a backup");
    assert_eq!((count(&log, "write-flash"), count(&log, "watchdog-reset")), (2, 1));
    let flash = it.flash();
    assert!(flash[0x7B_0000..].starts_with(&firmware("three", 0x2_0000)) && flash[..0x7B_0000] == before[..0x7B_0000]);
    let note = fs::read_to_string(format!("{}.add", it.file)).unwrap();
    assert!(note.trim_end().ends_with(" added") && !note.contains("1a:2b") && !note.contains("Three"), "{note}");

    let (end, out, log) = it.add("Three\n");
    assert_eq!((end, count(&log, "write-flash")), (End::Success, 0), "{out}");
    has(&out, &["on the reader already"]);
}

/// The backup of an addition that is done does not have what came to the reader since.
#[test]
fn another_firmware_with_the_backup_of_the_last_one() {
    let mut it = Try::named();
    assert_eq!(it.add(YES).0, End::Success);
    let before = it.flash();
    fs::write(&it.image, firmware("four", 0x2_0000)).unwrap();
    let (end, out, log) = it.add(YES);
    assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{out}");
    has(&out, &["An addition from this backup is done", "new name"]);
    assert!(it.flash() == before);
}

#[test]
fn into_the_chosen_slot() {
    let mut it = Try::new(&["--name", "Three", "--slot", "1"]);
    let (end, out, log) = it.add(YES);
    assert_eq!((end, count(&log, "write-flash")), (End::Success, 4), "{out}");
    has(&out, &["\"One\", in the first slot, goes", "\"Two\", in the second slot, stays.\n  It starts from now on"]);
}

/// Then the loader opens the menu at each start, so what starts does change.
#[test]
fn no_firmware_was_chosen() {
    let mut it = Try::named();
    let mut flash = it.flash();
    flash[0xE000..0x1_0000].fill(0xFF);
    it.put(&flash);
    let (end, out, _) = it.add(YES);
    assert_eq!(end, End::Success, "{out}");
    has(
        &out,
        &[
            "stays.\n  No firmware was chosen, so the boot menu opened at each start",
            "stays is chosen from now on, until",
        ],
    );
    assert!(!out.contains("still the one that starts"), "{out}");
}

/// A run was cut right after its image, and the owner gives another file now.
#[test]
fn another_file_after_a_cut() {
    for (how, lost) in [("1 after", true), ("1 middle", false)] {
        let mut it = Try::named().say("cut", how);
        assert_eq!(it.add(YES).0, End::Failure);
        it = it.say("cut", "0 ");
        let (_, out, _) = it.add("no\n");
        assert!(!out.contains("No backup has"), "{how}, the same file:\n{out}");
        fs::write(&it.image, firmware("four", 0x2_0000)).unwrap();
        let (end, out, _) = it.add(YES);
        assert_eq!(end, End::Success, "{how}: {out}");
        let asked = &out[..out.find("Type yes").unwrap()];
        assert_eq!(
            asked.contains("\"a_library\", in the second slot, goes too.\n  No backup has that one"),
            lost,
            "{asked}"
        );
        let two = if lost { "It is in the backup of the first run" } else { "After this it is only in the new backup" };
        has(asked, &[&format!("\"Two\", in the second slot, goes. {two}")]);
    }
}

#[test]
fn another_file_after_a_cut_into_an_empty_slot() {
    let mut it = Try::named().say("cut", "1 after");
    it.put(&installed([true, false], 0).1);
    assert_eq!(it.add(YES).0, End::Failure);
    it = it.say("cut", "0 ");
    fs::write(&it.image, firmware("four", 0x2_0000)).unwrap();
    let (end, out, _) = it.add(YES);
    assert_eq!(end, End::Success, "{out}");
    has(
        &out,
        &[
            "Nothing was in that slot before the first run.\n",
            "The run before put another file there: \"a_library\", in the second slot, goes.\n",
            "No backup has",
        ],
    );
}

#[test]
fn the_chosen_slot_holds_no_whole_firmware() {
    let mut it = Try::named();
    let mut flash = it.flash();
    flash[0x1_0000 + 5000] ^= 1;
    it.put(&flash);
    let (end, out, _) = it.add(YES);
    assert_eq!(end, End::Success, "{out}");
    has(
        &out,
        &[
            "\"Three\" goes into the first slot.\n  That slot held no whole firmware, so none is lost there.\n",
            "\"Two\", in the second slot, stays.\n  The chosen slot held none that starts, so the boot menu opened",
            "The one that stays is chosen from now on",
        ],
    );
    assert!(!out.contains("was there before") && !out.contains("\"One\""), "{out}");
}

/// Entries of otadata in the states "new" and "pending", which an update has until it says that it works.
#[test]
fn a_damaged_update_on_trial() {
    for state in [0u32, 1] {
        for (damaged, why) in [(true, "choose the other firmware in the boot menu"), (false, "Start it once")] {
            let mut it = Try::named();
            let mut flash = it.flash();
            flash[0xE000..0x1_0000].fill(0xFF);
            let entry = support::made::entry(3, state);
            flash[0xE000..0xE000 + entry.len()].copy_from_slice(&entry);
            flash[0x1_0000 + 5000] ^= u8::from(damaged);
            it.put(&flash);
            let (end, out, log) = it.add(YES);
            assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{out}");
            has(&out, &[why]);
        }
    }
}

#[test]
fn a_revision_that_is_none() {
    // The chip's own, and the three fuse words behind it.
    for what in ["revision", "0x60007040", "0x60007050", "0x6000706c"] {
        let mut it = Try::named().say(what, "unknown");
        let (end, out, log) = it.add(YES);
        assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{what}: {out}");
        has(&out, &["the revision of this reader's chip or of its fuses cannot be read"]);
        assert!(!out.contains("another revision"), "{out}");
    }
}

/// The fuse block is one that the new firmware does not take. That comes before the backup, which takes minutes.
#[test]
fn a_fuse_block_that_is_too_new() {
    let mut image = fs::read(&Try::named().image).unwrap();
    image[32 + 178..32 + 180].copy_from_slice(&199_u16.to_le_bytes());
    seal(&mut image);
    for (lifted, end) in [("0x0", End::Refusal), ("0x2", End::Success)] {
        let mut it = Try::named().say("0x6000706c", "0x2").say("0x60007040", lifted);
        fs::write(&it.image, &image).unwrap();
        let (got, out, log) = it.add(YES);
        assert_eq!(got, end, "{out}");
        if end == End::Refusal {
            has(&out, &["for another revision of the chip or of its fuses"]);
            assert_eq!((count(&log, "write-flash"), count(&log, "0x1000000")), (0, 0));
        }
    }
}

#[test]
fn nothing_is_written_without_a_yes() {
    for typed in ["", "y\n", "no\n"] {
        let mut it = Try::named();
        let before = it.flash();
        let (end, out, log) = it.add(typed);
        assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{typed:?}: {out}");
        assert!(it.flash() == before && !fs::exists(format!("{}.add", it.file)).unwrap());
        has(&out, &["Nothing was written", "needs a new name"]);
        let made = fs::read(&it.file).unwrap();
        let (end, out, log) = it.add(YES);
        assert_eq!((end, log.len()), (End::Refusal, 0), "{out}");
        assert!(fs::read(&it.file).unwrap() == made, "a backup was written over");
    }
}

/// Each write fails in turn, in four ways. The same command goes on, and makes no second backup.
#[test]
fn a_cut_at_each_write() {
    let more = ["--name", "Three", "--slot", "1"];
    let mut clean = Try::new(&more);
    let (_, _, log) = clean.add(YES);
    let (want, writes) = (&clean.flash(), count(&log, "write-flash"));
    std::thread::scope(|threads| {
        for how in ["before", "middle", "after", "wrong"] {
            threads.spawn(move || {
                for number in 1..=writes {
                    let mut it = Try::new(&more).say("cut", &format!("{number} {how}"));
                    let (end, out, log) = it.add(YES);
                    assert_eq!((end, count(&log, "write-flash")), (End::Failure, number), "{number} {how}: {out}");
                    assert_eq!(count(&log, "watchdog-reset"), 0);
                    has(
                        &out,
                        &["should be in download mode", r"it'\''s three.bin' --backup", "--name 'Three' --slot 1"],
                    );
                    // The names are only in the last write.
                    assert_eq!(out.contains("may show other names"), number == writes, "{number} {how}: {out}");
                    let made = fs::read(&it.file).unwrap();
                    it = it.say("cut", "0 ");
                    let (end, out, log) = it.add(YES);
                    let backups = count(&log, "read-flash 0x0 0x1000000");
                    assert_eq!((end, backups), (End::Success, 0), "{number} {how}: {out}");
                    assert!(it.flash() == *want, "{number} {how}");
                    assert!(fs::read(&it.file).unwrap() == made, "the good backup was replaced");
                }
            });
        }
    });
}

#[test]
fn every_refusal_writes_nothing() {
    type Change = fn(&mut Try);
    let cases: [(Change, bool, &str); 10] = [
        (|t| fs::remove_file(&t.image).unwrap(), false, "cannot be read"),
        (|t| fs::write(&t.file, "mine").unwrap(), false, "never overwrites"),
        (|t| fs::write(&t.image, &images()[0][..5000]).unwrap(), false, "damaged or cut off"),
        (|t| fs::write(&t.image, "no image").unwrap(), false, "no firmware image"),
        (|t| t.put(&installed([true, true], 0).0), false, "inkswitch is not whole on this reader"),
        (
            |t| {
                let mut flash = t.flash();
                flash[0x8000..0x8C00].copy_from_slice(&support::earlier_table());
                t.put(&flash);
            },
            false,
            "another build of inkswitch",
        ),
        (|t| t.more = vec!["--name", ""], false, "no name that the menu can show"),
        (|t| t.more = vec!["--name", "One"], true, "has this name already"),
        (
            |t| {
                let mut flash = t.flash();
                flash[0x8000..0x8C00].fill(0);
                t.put(&flash);
            },
            false,
            "the partition table is damaged",
        ),
        (
            |t| {
                let mut flash = t.flash();
                for at in [0x1_0000, 0x7B_0000] {
                    flash[at + 5000] ^= 1;
                }
                t.put(&flash);
            },
            true,
            "the second slot holds no whole firmware",
        ),
    ];
    for (change, after_the_backup, why) in cases {
        let mut it = Try::named();
        change(&mut it);
        let before = it.flash();
        let (end, out, log) = it.add(YES);
        assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{why}: {out}");
        assert!(it.flash() == before, "{why}");
        has(&out, &[why]);
        assert_eq!(count(&log, "read-flash 0x0 0x1000000") == 1, after_the_backup, "{why}");
        assert_eq!(out.contains("needs a new name"), after_the_backup, "{why}");
    }
    for more in [&["--slot", "3"][..], &["--name", "a", "--name", "b"], &["--keep", "1"]] {
        assert_eq!(Try::new(more).add(YES).0, End::Failure, "{more:?}");
    }
}

/// The question may stand there for hours. The reader that answers after it has to be the one from before.
#[test]
fn another_reader_after_the_yes() {
    let look = last_look(&Try::named().add(YES).2).to_string();
    let mut it = Try::named().say("swap", &look);
    let (end, out, log) = it.add(YES);
    assert!(out.contains("Type yes"), "{out}");
    assert_eq!((end, count(&log, "write-flash")), (End::Refusal, 0), "{out}");
    has(&out, &["from another reader", "Nothing was written"]);
}

/// Nothing else starts while the image is written, so the other firmware is looked at right before that.
#[test]
fn a_firmware_that_changed_is_not_left_alone() {
    let mut it = Try::new(&["--name", "Three", "--slot", "1"]).say("rot", "2 0x7b0100");
    let (end, out, log) = it.add(YES);
    assert_eq!((end, count(&log, "write-flash")), (End::Failure, 2), "{out}");
    has(&out, &["Stopped at 3 of", "has to be whole now"]);
    assert!(it.flash()[0x1_0000..].starts_with(&images()[0]), "the last whole firmware is gone");
}

/// A reader from before the mark gets it as the last write. Cut there it does not start, and the same command goes on although
/// the table says nothing any more.
#[test]
fn the_slots_are_marked_at_the_end() {
    let more = ["--name", "Three", "--slot", "2"];
    let old = || {
        let it = Try::new(&more);
        let mut flash = it.flash();
        flash[0x8000..0x8C00].copy_from_slice(&support::installed_table());
        it.put(&flash);
        it
    };
    let mut it = old();
    let (end, out, log) = it.add(YES);
    assert_eq!((end, count(&log, "write-flash")), (End::Success, 3), "{out}");
    let want = it.flash();
    assert!(want[0x8000..0x8C00] == support::marked_table()[..]);
    has(
        &out[..out.find("Type yes").unwrap()],
        &[
            "Both slots are marked as read-only",
            "use inkswitch add",
            "That was tried on an emulated reader, and not on a real one",
            "as the last step",
            "it needs USB",
        ],
    );
    assert!(!out.contains("The loader, the partition table and the card stay"), "{out}");
    for how in ["before", "middle", "after", "wrong"] {
        let mut it = old().say("cut", &format!("3 {how}"));
        let (end, out, _) = it.add(YES);
        assert_eq!(end, End::Failure, "{how}: {out}");
        has(&out, &["Reset does not help"]);
        assert!(!out.contains("may show other names"), "{how}: {out}");
        it = it.say("cut", "0 ");
        let (end, out, log) = it.add(YES);
        assert_eq!((end, count(&log, "read-flash 0x0 0x1000000")), (End::Success, 0), "{how}: {out}");
        assert!(it.flash() == want, "{how}");
    }

    // One that has the mark gets a third firmware without a write of the table.
    let mut it = Try::new(&more);
    let (end, out, log) = it.add(YES);
    assert_eq!((end, count(&log, "write-flash 0x8000"), count(&log, "0x8000 @")), (End::Success, 0, 0), "{out}");
    has(&out, &["Both slots are marked as read-only", "The loader, the partition table and the card stay"]);
}
