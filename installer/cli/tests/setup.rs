//! `inkswitch setup`, against the stand-in, which writes to a file. No test here can reach a reader.
#![cfg(all(unix, feature = "untried"))]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod bench;
#[path = "../../core/tests/support/mod.rs"]
mod support;

use std::fs;

use bench::{has, port, Bench};
use inkswitch::End;
use support::made::{built, entry, firmware, installed, named, sold, FIRST, NEW_SECOND, OTADATA};
use support::{profile, shipped_table, Reader};

const YES: &str = "yes\n";
const BOTH: [&str; 4] = ["--first-name", "One", "--second-name", "Two"];

struct Try {
    bench: Bench,
    file: String,
    build: String,
    more: Vec<String>,
}

impl Try {
    /// `more` is what comes behind the backup and the build, with `@` for the folder. In that are `three.bin` and `four.bin`.
    fn new(reader: &Reader, more: &[&str]) -> Self {
        let bench = Bench::new(reader);
        let path = |name: &str| bench.folder.join(name).to_str().unwrap().to_owned();
        let (file, build) = (path("it's new.bin"), path("build"));
        fs::create_dir(&build).unwrap();
        fs::write(bench.folder.join("build/bootloader.bin"), built().loader).unwrap();
        fs::write(bench.folder.join("build/inkswitch_menu.bin"), built().menu).unwrap();
        fs::write(path("three.bin"), firmware("three", 0x2_0000)).unwrap();
        fs::write(path("four.bin"), firmware("four", 0x3_0000)).unwrap();
        let mut it = Self { bench, file, build, more: Vec::new() };
        it.ask(more);
        it
    }

    fn ask(&mut self, more: &[&str]) {
        self.more = more.iter().map(|m| m.replace('@', self.bench.folder.to_str().unwrap())).collect();
    }

    fn say(mut self, key: &str, value: &str) -> Self {
        self.bench = self.bench.say(key, value);
        self
    }

    fn setup(&mut self, typed: &str) -> (End, String, Vec<String>) {
        typed.clone_into(&mut self.bench.typed);
        let _ = fs::remove_file(self.bench.folder.join("log"));
        let mut args = vec!["--backup", &self.file, "--build", &self.build];
        args.extend(self.more.iter().map(String::as_str));
        self.bench.run("setup", &[port("/dev/reader")], &args)
    }

    fn flash(&self) -> Vec<u8> {
        fs::read(self.bench.folder.join("flash")).unwrap()
    }

    fn put(&self, flash: &[u8]) {
        fs::write(self.bench.folder.join("flash"), flash).unwrap();
    }

    fn beside(&self, ending: &str) -> Vec<u8> {
        fs::read(format!("{}{ending}", self.file)).unwrap()
    }
}

/// A reader as sold with two firmwares, where the second one starts.
fn two() -> Reader {
    sold([Some(&firmware("one", 0x3_0000)), Some(&firmware("two", 0x5_0000))], [Some((7, 2)), Some((8, 2))])
}

fn with_inkswitch(chosen: u32) -> Reader {
    let mut reader = Reader::as_sold();
    reader.flash = installed([true, true], chosen).1;
    reader
}

fn writes(log: &[String]) -> usize {
    log.iter().filter(|l| l.contains("write-flash")).count()
}

fn asked(out: &str) -> &str {
    &out[..out.find("Type yes").unwrap_or_else(|| panic!("it did not ask:\n{out}"))]
}

fn new(first: &str, second: &str) -> Vec<String> {
    let mut args = vec!["--first".to_owned(), first.to_owned(), "--second".to_owned(), second.to_owned()];
    args.extend(BOTH.map(str::to_owned));
    args
}

fn args(owned: &[String]) -> Vec<&str> {
    owned.iter().map(String::as_str).collect()
}

/// One backup, one yes, inkswitch, and a new firmware beside the one that is there.
#[test]
fn a_reader_as_sold() {
    let mut it = Try::new(&two(), &["--first", "@/three.bin", "--second", "keep", "--second-name", "Mine"]);
    let before = it.flash();
    let (end, out, log) = it.setup("Three\nyes\n");
    assert_eq!(end, End::Success, "{out}");
    has(
        asked(&out),
        &[
            "A name for the new firmware for the first slot",
            "\"Three\" in the first slot. It is new.",
            "\"Mine\" in the second slot. It stays there, but the slot begins at another place.",
            "\"Mine\", in the second slot, is the one that starts",
            "You named none with --start, so inkswitch took it: it is the one that starts now.",
            "\"a_library\" goes. After this it is only in the new backup.",
            "Both slots are marked as read-only",
            "inkswitch cannot tell whether \"Three\" keeps to the mark",
            "cannot tell whether a file was made for this reader",
            "One may change\nwhat the other saved",
            "while the loader or the table is written, the reader does not start.\nThen it needs USB: run the same command again",
            "This was tested on an emulated reader, and not on a real one yet.",
            "inkswitch restore '",
            "write-flash --flash-mode keep",
        ],
    );
    assert_eq!(out.matches("Type yes").count(), 1, "{out}");
    assert_eq!(log.iter().filter(|l| l.contains("read-flash 0x0 0x1000000")).count(), 1, "one backup");
    let first = |what: &str| log.iter().position(|l| l.contains(what)).unwrap();
    assert!(first("read-flash 0x0 0x1000000") < first("write-flash"), "it wrote before there was a backup");
    assert!(it.beside("") == before && it.beside(".originals") == before[..0x9000]);
    let flash = it.flash();
    assert!(flash[FIRST..].starts_with(&firmware("three", 0x2_0000)));
    assert!(flash[NEW_SECOND..].starts_with(&firmware("two", 0x5_0000)));
    assert_eq!(named(&flash), Some(1));
    let note = String::from_utf8(it.beside(".setup")).unwrap();
    assert!(note.trim_end().ends_with(" set up") && !note.contains("1a:2b") && !note.contains("Mine"), "{note}");

    it.ask(&["--first", "@/three.bin", "--first-name", "Three", "--second", "keep", "--second-name", "Mine"]);
    let (end, out, log) = it.setup(YES);
    assert_eq!((end, writes(&log)), (End::Success, 0), "{out}");
    has(&out, &["set up like this already"]);
}

#[test]
fn a_reader_with_inkswitch() {
    let mut it = Try::new(&with_inkswitch(0), &args(&new("@/three.bin", "@/four.bin")));
    it.more.extend(["--start".to_owned(), "2".to_owned()]);
    let before = it.flash();
    let (end, out, _) = it.setup(YES);
    assert_eq!(end, End::Success, "{out}");
    let told = asked(&out);
    has(
        told,
        &[
            "\"One\" in the first slot. It is new.\n  \"Two\" in the second slot. It is new.\n",
            "\"Two\", in the second slot, is the one that starts",
            "The loader, the partition table and the card stay as they are.",
        ],
    );
    for not in ["You named none", "needs USB", "not seen to work"] {
        assert!(!told.contains(not), "{not}: {told}");
    }
    assert_eq!(told.matches("goes. After this it is only in the new backup.").count(), 2, "{told}");
    let flash = it.flash();
    assert!(flash[..0x9000] == before[..0x9000] && it.beside("") == before);
    assert!(!fs::exists(format!("{}.originals", it.file)).unwrap());
    assert!(flash[NEW_SECOND..].starts_with(&firmware("four", 0x3_0000)));
    assert_eq!(named(&flash), Some(1));
}

#[test]
fn without_a_yes_nothing_is_written() {
    let mut it = Try::new(&two(), &args(&new("keep", "keep")));
    let before = it.flash();
    for typed in ["no\n", "", "y\n"] {
        let (end, out, log) = it.setup(typed);
        assert_eq!((end, writes(&log)), (End::Refusal, 0), "{out}");
        has(&out, &["The backup stays. The next run needs a new name"]);
        assert!(it.flash() == before && !fs::exists(format!("{}.originals", it.file)).unwrap());
        it.file.push('n');
    }
}

/// The only firmware is in the second slot, and has to move.
#[test]
fn what_moves_is_told_and_starts() {
    let reader = sold([None, Some(&firmware("two", 0x5_0000))], [None, Some((2, u32::MAX))]);
    let mut it = Try::new(&reader, &["--first", "keep", "--second", "keep", "--start", "2"]);
    let (end, out, log) = it.setup(YES);
    assert_eq!((end, writes(&log)), (End::Refusal, 0), "{out}");
    has(&out, &["the second slot is to start and would hold no firmware", "moves to the first", "Leave --start"]);
    let mut it = Try::new(&reader, &["--first", "keep", "--second", "keep"]);
    let (end, out, _) = it.setup(YES);
    assert_eq!(end, End::Success, "{out}");
    has(
        asked(&out),
        &[
            "\"a_library\" in the first slot. It moves there from the second slot",
            "Nothing in the second slot.",
            "\"a_library\", in the first slot, is the one that starts",
            "it is the one that starts now",
        ],
    );
    assert!(it.flash()[FIRST..].starts_with(&firmware("two", 0x5_0000)));
}

/// A maker's full package has a loader and a table of its own. Only its firmware is taken.
#[test]
fn a_full_package() {
    let mut package = vec![0xFF; 0x1_0000];
    package[0x8000..0x8000 + shipped_table(&profile()).len()].copy_from_slice(&shipped_table(&profile()));
    let app = firmware("three", 0x2_0000);
    package.extend(&app);
    let mut it = Try::new(&two(), &args(&new("keep", "@/package.bin")));
    fs::write(it.bench.folder.join("package.bin"), &package).unwrap();
    let (end, out, _) = it.setup(YES);
    assert_eq!(end, End::Success, "{out}");
    assert!(it.flash()[NEW_SECOND..].starts_with(&app));
}

/// The same command goes on, and ends in the flash of a run that nobody cut.
#[test]
fn a_run_after_a_cut() {
    for (reader, what) in [(two(), new("@/three.bin", "@/four.bin")), (with_inkswitch(1), new("@/three.bin", "keep"))] {
        let mut more = what.clone();
        more.extend(["--start".to_owned(), "1".to_owned()]);
        let mut whole = Try::new(&reader, &args(&more));
        let (end, out, log) = whole.setup(YES);
        assert_eq!(end, End::Success, "{out}");
        for number in 1..=writes(&log) {
            let mut it = Try::new(&reader, &args(&more)).say("cut", &format!("{number} middle"));
            let (end, out, _) = it.setup(YES);
            assert_eq!(end, End::Failure, "{out}");
            has(
                &out,
                &["Stopped at", "run this again", "--first '", "--first-name 'One'", "--start 1\n", "it'\\''s new.bin"],
            );
            it = it.say("cut", "0 ");
            let (end, out, log) = it.setup(YES);
            if end == End::Refusal {
                // esptool found no table that it knows, so nothing says what this reader is.
                has(&out, &["cut off in the partition table", "inkswitch restore '"]);
                assert_eq!(writes(&log), 0);
                continue;
            }
            assert_eq!(end, End::Success, "write {number}: {out}");
            assert!(!out.contains("First, a full backup"), "{out}");
            assert!(it.flash() == whole.flash(), "write {number}");
            if number > 1 {
                has(asked(&out), &["goes on where it stopped", "It is in the backup of the first run"]);
            }
        }
    }
}

/// A run was cut right after its first firmware, and the owner gives another file now.
#[test]
fn another_file_after_a_cut() {
    let mut more = new("keep", "@/three.bin");
    let mut it = Try::new(&with_inkswitch(0), &args(&more)).say("cut", "1 after");
    let (end, out, _) = it.setup(YES);
    assert_eq!(end, End::Failure, "{out}");
    it = it.say("cut", "0 ");
    let (_, out, _) = it.setup("no\n");
    assert!(!out.contains("No backup has"), "{out}");
    more[3] = "@/four.bin".to_owned();
    it.ask(&args(&more));
    let (end, out, _) = it.setup(YES);
    assert_eq!(end, End::Success, "{out}");
    let told = asked(&out);
    has(
        told,
        &[
            "\"a_library\", in the second slot, goes too.",
            "No backup has that one",
            "It is in the backup of the first run",
        ],
    );
    assert!(!told.contains("After this it is only in"), "{told}");
    assert!(it.flash()[NEW_SECOND..].starts_with(&firmware("four", 0x3_0000)));
}

/// What can be known without the backup is told before it, because it takes minutes.
#[test]
fn refused_before_the_backup() {
    let mut damaged = firmware("three", 0x2_0000);
    damaged[5000] ^= 1;
    for (more, typed, says) in [
        (vec!["--first", "@/no.bin", "--second", "keep"], YES, "no.bin cannot be read"),
        (vec!["--first", "@/damaged.bin", "--second", "keep"], YES, "damaged.bin: "),
        (vec!["--first", "@/text.bin", "--second", "keep"], YES, "text.bin: the file holds no partition table"),
        (vec!["--first", "keep", "--second", "keep", "--first-name", " One"], YES, "no name that the menu can show"),
        (vec!["--first", "@/three.bin", "--second", "keep"], "\t\u{e9}\n", "no name that the menu can show"),
        (vec!["--first", "@/three.bin", "--second", "@/four.bin"], "Three\nFour\nyes\n", "none was named to start"),
    ] {
        let mut it = Try::new(&two(), &more);
        fs::write(it.bench.folder.join("damaged.bin"), &damaged).unwrap();
        fs::write(it.bench.folder.join("text.bin"), "a text").unwrap();
        let (end, out, log) = it.setup(typed);
        assert_eq!((end, writes(&log)), (End::Refusal, 0), "{more:?}: {out}");
        has(&out, &[says]);
        assert!(!out.contains("First, a full backup"), "{more:?}: {out}");
        assert!(!fs::exists(&it.file).unwrap());
    }
}

#[test]
fn refused_by_the_reader() {
    // An install that was cut off has a backup of its own.
    let mut reader = with_inkswitch(0);
    reader.flash[..16].fill(0);
    let mut it = Try::new(&reader, &args(&new("keep", "keep")));
    let (end, out, _) = it.setup(YES);
    assert_eq!(end, End::Refusal);
    has(&out, &["inkswitch is only partly on this reader"]);
    assert!(!out.contains("First, a full backup"), "{out}");

    // An update that did not say yet that it works.
    let mut reader = two();
    reader.flash[OTADATA + 0x1000..OTADATA + 0x1020].copy_from_slice(&entry(8, 1));
    let mut it = Try::new(&reader, &args(&new("keep", "keep")));
    let before = it.flash();
    let (end, out, log) = it.setup(YES);
    assert_eq!((end, writes(&log)), (End::Refusal, 0), "{out}");
    has(&out, &["has not said yet that it works", "The backup stays"]);
    assert!(it.flash() == before);
}

/// The name of a firmware that stays is asked for if it does not say one.
#[test]
fn a_firmware_without_a_name() {
    let mut nameless = firmware("two", 9000);
    nameless[80..112].fill(0);
    support::made::seal(&mut nameless);
    let reader = sold([Some(&firmware("one", 9000)), Some(&nameless)], [Some((1, 2)), None]);
    let mut it = Try::new(&reader, &["--first", "keep", "--second", "keep"]);
    let (end, out, _) = it.setup("Mine\nyes\n");
    assert_eq!(end, End::Success, "{out}");
    has(&out, &["A name for the firmware in the second slot", "\"Mine\" in the second slot"]);
}

/// The same where that firmware moves: its name is typed for the second slot, and goes with it, also in a run after a cut.
#[test]
fn a_firmware_without_a_name_that_moves() {
    let mut nameless = firmware("two", 9000);
    nameless[80..112].fill(0);
    support::made::seal(&mut nameless);
    let reader = sold([None, Some(&nameless)], [None, Some((2, u32::MAX))]);
    let mut it = Try::new(&reader, &["--first", "keep", "--second", "keep"]).say("cut", "3 middle");
    let (end, out, _) = it.setup("Mine\nyes\n");
    assert_eq!(end, End::Failure, "{out}");
    has(
        &out,
        &["\"Mine\" in the first slot. It moves there", " --first keep --second keep --second-name 'Mine' --start 1\n"],
    );
    it = it.say("cut", "0 ");
    it.ask(&["--first", "keep", "--second", "keep", "--second-name", "Mine", "--start", "1"]);
    let (end, out, _) = it.setup(YES);
    assert_eq!(end, End::Success, "{out}");
    has(asked(&out), &["\"Mine\" in the first slot. It moves there", "goes on where it stopped"]);
    assert!(it.flash()[FIRST..].starts_with(&nameless));
    assert!(it.flash()[0xFC_E000..0xFD_0000].windows(4).any(|w| w == b"Mine"), "the menu has the name");
}

/// A new firmware for the only slot with one: nothing else could start meanwhile. It is not said that both are new.
#[test]
fn the_only_firmware_is_not_written_over() {
    let app = firmware("one", 0x3_0000);
    let mut there = Reader::as_sold();
    there.flash = installed([true, false], 0).1;
    for (reader, what) in [
        (sold([Some(&app), None], [Some((1, 2)), None]), ["--first", "@/three.bin", "--second", "keep"]),
        (there, ["--first", "@/three.bin", "--second", "keep"]),
    ] {
        let mut it = Try::new(&reader, &what);
        let (end, out, log) = it.setup("Three\nyes\n");
        assert_eq!((end, writes(&log)), (End::Refusal, 0), "{out}");
        has(
            &out,
            &["nothing else would start while the first slot is written. Put the new firmware into the second slot"],
        );
    }
}

/// Nothing on it starts now. The owner reads until when that stays so, and a run after a cut goes on.
#[test]
fn a_reader_on_which_nothing_starts() {
    let mut there = with_inkswitch(1);
    for at in [FIRST, NEW_SECOND] {
        there.flash[at + 0x1000] ^= 1;
    }
    let (first, second) =
        (["--first", "@/three.bin", "--second", "keep"], ["--first", "keep", "--second", "@/three.bin"]);
    for (reader, what, slot, steps) in [
        (sold([None, None], [None, None]), first, "first", "steps 1 to 2 of"),
        (sold([None, None], [None, None]), second, "second", "steps 1 to 6 of"),
        (there, second, "second", "step 1 of"),
    ] {
        let mut it = Try::new(&reader, &what).say("cut", "1 middle");
        let (end, out, _) = it.setup("Three\nyes\n");
        assert_eq!(end, End::Failure, "{out}");
        has(
            asked(&out),
            &[
                &format!("\"Three\", in the {slot} slot, is the one that starts"),
                "inkswitch took it: it is the only one.",
                &format!("If it is cut off in {steps}"),
            ],
        );
        has(&out, &["Reset does not help"]);
        it = it.say("cut", "0 ");
        let (end, out, _) = it.setup("Three\nyes\n");
        assert_eq!(end, End::Success, "{out}");
        assert_eq!(named(&it.flash()), Some(u32::from(slot == "second")));

        let mut it = Try::new(&reader, &["--first", "keep", "--second", "keep"]);
        let (end, out, log) = it.setup(YES);
        assert_eq!((end, writes(&log)), (End::Refusal, 0), "{out}");
        has(&out, &["neither slot holds a whole firmware"]);
    }
    // It moves nowhere, so nobody is told that.
    let mut it = Try::new(&sold([None, None], [None, None]), &[&first[..], &["--start", "2"]].concat());
    let (end, out, _) = it.setup("Three\nyes\n");
    assert_eq!(end, End::Refusal, "{out}");
    has(&out, &["the second slot is to start and would hold no firmware"]);
    assert!(!out.contains("moves to the first"), "{out}");
}

/// Something came to the reader since the backup, so a run may not go on from it.
#[test]
fn a_reader_that_changed_since() {
    let mut it = Try::new(&with_inkswitch(0), &args(&new("keep", "@/three.bin"))).say("cut", "1 after");
    assert_eq!(it.setup(YES).0, End::Failure);
    it = it.say("cut", "0 ");
    let mut flash = it.flash();
    flash[FIRST + 0x1000] ^= 1;
    it.put(&flash);
    let (end, out, log) = it.setup(YES);
    assert_eq!((end, writes(&log)), (End::Refusal, 0), "{out}");
    has(&out, &["not as a set-up that was cut off leaves it"]);
}

#[test]
fn what_is_not_understood() {
    let it = Try::new(&two(), &[]);
    for more in [
        vec!["--first", "keep"],
        vec!["--first", "keep", "--second", "keep", "--start", "3"],
        vec!["--first", "keep", "--second", "keep", "--name", "One"],
        vec!["--first", "keep", "--second", "keep", "--first", "keep"],
    ] {
        let args = [&["--backup", &it.file, "--build", &it.build], &more[..]].concat();
        let (end, out, log) = it.bench.run("setup", &[port("/dev/reader")], &args);
        assert_eq!((end, log.len()), (End::Failure, 0), "{more:?}");
        has(&out, &["usage: ", "inkswitch setup"]);
    }
    let (end, _, log) = it.bench.run("check", &[port("/dev/reader")], &["--first", "keep"]);
    assert_eq!((end, log.len()), (End::Failure, 0));
}
