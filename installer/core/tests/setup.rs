//! Both slots with one list: every pair of choices, on every state of the slots and of otadata, with a cut in each write.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use std::fmt::Write as _;
use std::{env, fs, path::Path};

use inkswitch_core::add::Released;
use inkswitch_core::backup::CheckedBackup;
use inkswitch_core::install::InstallRefusal;
use inkswitch_core::record::{decode, Record, Sector};
use inkswitch_core::releases::Firmware as Known;
use inkswitch_core::setup::{fits, plan, unsaved, Choice, Data, Setup, SetupRefusal, Standing, Wish};
use inkswitch_core::steps::{Part, Write};
use inkswitch_core::{inside, table, Inkswitch, Report};
use support::made::{
    after, backup, built, entry, firmware, installed, named, newer, seal, sold, FIRST, NEW_SECOND, OTADATA, SECOND,
};
use support::{installed_table, marked_table, profile, repository, Reader};

const UNDEFINED: u32 = u32::MAX;
const RECORD: usize = 0xFC_E000;
const PARTS_NOT_OURS: [std::ops::Range<usize>; 2] = [0x9000..0xE000, 0xFD_0000..0x100_0000];

type Entries = [Option<(u32, u32)>; 2];

/// What otadata has in its two sectors, and which slot started before the one that it names.
const OTADATAS: [(&str, Entries, Option<u8>); 6] = [
    ("names nothing", [None, None], None),
    ("names slot 1", [Some((1, UNDEFINED)), None], None),
    ("names slot 2", [None, Some((2, UNDEFINED))], None),
    ("names slot 1, before it slot 2", [Some((3, UNDEFINED)), Some((2, 2))], Some(1)),
    ("names slot 2, before it slot 1", [Some((1, 2)), Some((2, 2))], Some(0)),
    ("names slot 1, and slot 2 was undone", [Some((1, 2)), Some((2, 4))], None),
];

/// The firmwares that can be there: in slot 1, in slot 2, new for slot 1, new for slot 2. Those that are there are long
/// enough to run through the place that another one has to move to or from.
struct Images([Vec<u8>; 4]);

impl Images {
    fn new() -> Self {
        Self(
            [("one", 0x3_0000), ("two", 0x5_0000), ("three", 0x2_0000), ("four", 0x4_1000)]
                .map(|(t, l)| firmware(t, l)),
        )
    }

    fn slot(&self, state: &str, slot: usize) -> Option<Vec<u8>> {
        let mut image = self.0[slot].clone();
        match state {
            "empty" => return None,
            "damaged" => {
                let half = image.len() / 2;
                image[half] ^= 1;
            }
            _ => {}
        }
        Some(image)
    }
}

fn released(file: &[u8]) -> Released {
    Released::new(&profile(), Reader::as_sold().revisions(), file).unwrap()
}

fn known() -> Vec<Known> {
    inkswitch_core::releases::releases(
        &fs::read_to_string(repository().join("profiles/releases.toml")).unwrap(),
        &[profile().model],
    )
    .unwrap_or_default()
}

/// The slot that starts, and its bytes from there on: by the table that is in the flash, and by otadata. As both loaders
/// do it, the other slot starts if the named one is not whole.
fn starts<'a>(flash: &'a [u8], images: &Images) -> Option<(u8, &'a [u8])> {
    let table = table::parse(&flash[0x8000..0x8C00], 16 << 20);
    let slot = u8::try_from(named(flash).unwrap_or(0)).unwrap();
    [slot, 1 - slot].into_iter().find_map(|slot| {
        let bytes = &flash[table.find(0, 0x10 + slot)?.offset as usize..];
        images.0.iter().any(|i| bytes.starts_with(i)).then_some((slot, bytes))
    })
}

fn record(flash: &[u8]) -> Option<Record> {
    let read = |at: usize| match decode(&flash[at..at + 4096]) {
        Sector::Valid(record) => Some(*record),
        _ => None,
    };
    [RECORD, RECORD + 4096].into_iter().filter_map(read).max_by_key(|r| r.sequence)
}

fn writes(setup: &Setup) -> &[Write] {
    setup.steps.writes("yes").unwrap()
}

/// A flash that a set-up may begin from, and what is where.
struct Case {
    text: String,
    is_there: bool,
    slots: [&'static str; 2],
    before: Option<u8>,
    is_undone: bool,
    report: Report,
    flash: Vec<u8>,
    backup: CheckedBackup,
}

fn cases(images: &Images, is_there: bool) -> Vec<Case> {
    let (_, base) = installed([true, true], 0);
    let mut out = Vec::new();
    for (otadata, entries, before) in OTADATAS {
        for first in ["whole", "damaged", "empty"] {
            for second in ["whole", "damaged", "empty"] {
                let slots = [images.slot(first, 0), images.slot(second, 1)];
                let (report, flash) = if is_there {
                    let mut flash = base.clone();
                    flash[OTADATA..OTADATA + 0x2000].fill(0xFF);
                    for (at, e) in [OTADATA, OTADATA + 0x1000].into_iter().zip(entries) {
                        let e = e.map(|(sequence, state)| entry(sequence, state)).unwrap_or_default();
                        flash[at..at + e.len()].copy_from_slice(&e);
                    }
                    for (at, image) in [FIRST, NEW_SECOND].into_iter().zip(&slots) {
                        flash[at..at + 0x10_0000].fill(0xFF);
                        let image = image.as_deref().unwrap_or_default();
                        flash[at..at + image.len()].copy_from_slice(image);
                    }
                    // As after an install, but with these firmwares: the record does not know them yet.
                    flash[RECORD..RECORD + 0x2000].fill(0xFF);
                    (inside(&[profile()], "ESP32-S3", flash.clone()), flash)
                } else {
                    let reader = sold([slots[0].as_deref(), slots[1].as_deref()], entries);
                    (reader.check().0, reader.flash)
                };
                out.push(Case {
                    text: format!("otadata {otadata}; slot 1 {first}; slot 2 {second}"),
                    is_there,
                    slots: [first, second],
                    before,
                    is_undone: otadata.contains("undone"),
                    report,
                    backup: backup(&flash),
                    flash,
                });
            }
        }
    }
    out
}

const PAIRS: [[bool; 2]; 4] = [[false, false], [true, false], [false, true], [true, true]];

fn planned(case: &Case, new: [Option<&Released>; 2], start: u8) -> Result<Setup, SetupRefusal> {
    let choice = |slot: usize, kept, came| new[slot].map_or(Choice::Keep(Some(kept)), |r| Choice::New(r, came));
    let choices = [choice(0, "One", "Three"), choice(1, "Two", "Four")];
    plan(
        &profile(),
        &case.report,
        &case.backup,
        &built(),
        Wish { choices, start: Some(start) },
        Data { known: &[], rules: "" },
    )
}

/// Runs the list, with cuts inside each write, and holds every claim of the plan against the flash.
fn hold(case: &Case, got: &Setup, images: &Images, text: &str) {
    let old = &case.flash[..];
    let mut flash = old.to_vec();
    let runs = starts(old, images).map(|(slot, _)| slot);
    assert_eq!(runs.is_none(), !case.slots.contains(&"whole"), "{text}");
    let place = |slot: u8| {
        if slot == 0 {
            FIRST
        } else if case.is_there {
            NEW_SECOND
        } else {
            SECOND
        }
    };
    assert_eq!(got.anchors.len(), writes(got).len(), "{text}");
    for (n, (write, anchor)) in writes(got).iter().zip(&got.anchors).enumerate() {
        let whole = flash[write.range()].to_vec();
        for cut in [0, 16, write.bytes.len() / 2] {
            flash[write.range()].fill(0xFF);
            flash[write.range().start..write.range().start + cut].copy_from_slice(&write.bytes[..cut]);
            if matches!(write.part, Part::Loader | Part::Table) {
                continue; // it needs its backup
            }
            if matches!(write.part, Part::Choice(_)) && cut >= 32 {
                continue; // the entry is whole, and as good as written
            }
            let (now, says) = (starts(&flash, images), anchor.map(|a| a.slot));
            assert_eq!(now.map(|(slot, _)| slot), says, "{text}: write {n}, cut at {cut}");
            let (Some((slot, bytes)), Some(anchor)) = (now, anchor) else {
                assert_eq!(runs, None, "{text}: something started before write {n}");
                continue;
            };
            // The menu starts by itself only what otadata names. Here that costs no write more.
            assert!(runs.is_some() || named(&flash) == Some(u32::from(slot)), "{text}: write {n} needs the menu");
            let is = images.0.iter().position(|i| bytes.starts_with(i)).unwrap();
            let was = |at: usize| images.0.iter().position(|i| old[at..].starts_with(i));
            match anchor.standing {
                Standing::Runs => assert_eq!((Some(slot), Some(is)), (runs, was(place(slot))), "{text}: write {n}"),
                Standing::Copied => {
                    assert_eq!((Some(1 - slot), Some(is)), (runs, was(place(1 - slot))), "{text}: write {n}");
                }
                Standing::Before => assert_eq!((case.before, Some(is)), (Some(slot), was(place(slot))), "{text}: {n}"),
                Standing::Unnamed => {
                    assert_ne!(Some(slot), runs, "{text}: write {n}");
                    assert_ne!(case.before, Some(slot), "{text}: write {n}");
                    assert_eq!(Some(is), was(place(slot)), "{text}: write {n}");
                }
                Standing::New => assert!(is == 2 + usize::from(slot), "{text}: write {n}"),
            }
        }
        flash[write.range()].copy_from_slice(&whole);
        write.apply(&mut flash);
        // What starts after a write is what a cut in the next one leaves. After the last one something does.
        let says = got.anchors.get(n + 1).is_none_or(Option::is_some);
        assert_eq!(starts(&flash, images).is_some(), says, "{text}: after write {n}");
        if let Some(record) = record(&flash) {
            let there = &record.slots[usize::from(record.chosen)];
            assert!(!there.name.is_empty(), "{text}: after {n} the record names a slot without a firmware to start");
        }
    }
    // The end is what the plan says.
    let end = inside(&[profile()], "ESP32-S3", flash.clone());
    assert_eq!(end.inkswitch, Some(Inkswitch::Whole), "{text}");
    assert_eq!(starts(&flash, images).unwrap().0, got.start, "{text}");
    for range in PARTS_NOT_OURS {
        assert!(flash[range.clone()] == old[range.clone()], "{text}: {range:x?} was touched");
    }
    let record = record(&flash);
    for (slot, at) in [FIRST, NEW_SECOND].into_iter().enumerate() {
        let is = images.0.iter().find(|i| flash[at..].starts_with(i));
        let sum = is.map(|i| <[u8; 32]>::from(<sha2::Sha256 as sha2::Digest>::digest(i)));
        assert_eq!(got.after[slot].as_ref().map(|s| s.sha256), sum, "{text}: slot {slot}");
        if let (Some(record), false) = (&record, writes(got).is_empty()) {
            assert_eq!(got.after[slot].as_ref().map_or("", |s| &s.name), record.slots[slot].name, "{text}");
            assert_eq!(record.chosen, got.start, "{text}");
        }
    }
}

fn every_case(is_there: bool) -> String {
    let images = Images::new();
    let (three, four) = (released(&images.0[2]), released(&images.0[3]));
    let mut lists = String::new();
    for case in cases(&images, is_there) {
        for pair in PAIRS {
            for start in [0, 1] {
                let new = [pair[0].then_some(&three), pair[1].then_some(&four)];
                let word = |new: bool| if new { "new" } else { "keep" };
                let ask = format!("{} and {}, start {}", word(pair[0]), word(pair[1]), start + 1);
                let text = format!("{}; {ask}", case.text);
                write!(lists, "{text}:").unwrap();
                match planned(&case, new, start) {
                    Ok(got) => {
                        hold(&case, &got, &images, &text);
                        for (write, anchor) in writes(&got).iter().zip(&got.anchors) {
                            let needs_usb = matches!(write.part, Part::Loader | Part::Table);
                            let anchor = anchor.map(|a| format!("{:?} {}", a.standing, a.slot + 1));
                            let anchor = anchor.unwrap_or_else(|| "nothing".to_owned());
                            write!(lists, " {:?} [{}];", write.part, if needs_usb { "USB" } else { &anchor }).unwrap();
                        }
                        let kept_undone = case.is_undone && case.slots[1] == "whole" && !pair[1];
                        assert!(!kept_undone, "{text}: an update that was undone is kept");
                    }
                    Err(why) => {
                        write!(lists, " refused, {why:?}").unwrap();
                        // It is refused for a reason that is there.
                        let whole = case.slots.map(|s| s == "whole");
                        let one = pair.iter().zip(whole).filter(|(new, whole)| **new || *whole).count();
                        match why {
                            SetupRefusal::Install(InstallRefusal::NoFirmware) => {
                                assert_eq!((whole, pair), ([false; 2], [false; 2]), "{text}");
                            }
                            SetupRefusal::NothingToStart(_) => assert_eq!(one, 1, "{text}"),
                            SetupRefusal::NothingElse(slot) => {
                                assert!(pair[usize::from(slot)] && !pair[usize::from(1 - slot)], "{text}");
                                assert!(!whole[usize::from(1 - slot)], "{text}");
                            }
                            SetupRefusal::Undone(slot) => assert!(slot == 1 && case.is_undone && whole[1], "{text}"),
                            _ => panic!("{text}: {why:?}"),
                        }
                    }
                }
                lists.push('\n');
            }
        }
    }
    lists
}

/// `UPDATE_LISTS=1 cargo test --test setup` writes the files again. A difference is on purpose or a fault.
fn as_written_down(file: &str, now: &str) {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join(file);
    if env::var_os("UPDATE_LISTS").is_some() {
        fs::write(&file, now).unwrap();
    }
    let before = fs::read_to_string(&file).unwrap();
    let differ: Vec<String> =
        before.lines().zip(now.lines()).filter(|(a, b)| a != b).map(|(a, b)| format!("- {a}\n+ {b}")).collect();
    assert!(differ.is_empty() && before == now, "{} lists differ:\n{}", differ.len(), differ.join("\n"));
}

#[test]
fn what_the_plan_says_starts_after_every_write_on_a_reader_as_sold() {
    as_written_down("setup_lists_sold.txt", &every_case(false));
}

#[test]
fn what_the_plan_says_starts_after_every_write_with_inkswitch_there() {
    as_written_down("setup_lists_there.txt", &every_case(true));
}

fn case(images: &Images, is_there: bool, text: &str) -> Case {
    cases(images, is_there).into_iter().find(|c| c.text == text).unwrap()
}

#[test]
fn the_name_goes_with_the_firmware_that_is_copied() {
    let images = Images::new();
    let case = case(&images, false, "otadata names slot 2; slot 1 empty; slot 2 whole");
    let rules = "library \"a_library\"\n";
    let with = |choices| {
        plan(
            &profile(),
            &case.report,
            &case.backup,
            &built(),
            Wish { choices, start: Some(0) },
            Data { known: &[], rules },
        )
        .map(|s| s.after)
    };
    let after = with([Choice::Keep(None), Choice::Keep(Some("Mine"))]).unwrap();
    let first = after[0].as_ref().unwrap();
    assert_eq!((first.name.as_str(), first.standing), ("Mine", Standing::Copied));
    assert_eq!(after[1], None, "it moved");
    // Nothing gives it a name.
    assert_eq!(with([Choice::Keep(None), Choice::Keep(None)]).unwrap_err(), SetupRefusal::NoName(1));
}

#[test]
fn names_are_checked_and_differ() {
    let images = Images::new();
    let new = released(&images.0[2]);
    for is_there in [false, true] {
        let case = case(&images, is_there, "otadata names slot 1; slot 1 whole; slot 2 whole");
        let with = |choices| {
            plan(
                &profile(),
                &case.report,
                &case.backup,
                &built(),
                Wish { choices, start: Some(0) },
                Data { known: &[], rules: "" },
            )
        };
        let same = with([Choice::Keep(Some("One")), Choice::New(&new, "One")]);
        assert_eq!(same.unwrap_err(), SetupRefusal::SameName);
        for bad in ["", " a space", "a name that is longer than the 32 bytes", "two\nlines"] {
            for choices in [
                [Choice::Keep(Some(bad)), Choice::Keep(Some("Two"))],
                [Choice::Keep(Some("One")), Choice::New(&new, bad)],
            ] {
                let want = SetupRefusal::Install(InstallRefusal::Name(bad.to_owned()));
                assert_eq!(with(choices).unwrap_err(), want);
            }
        }
    }
}

/// The very bytes that are there: no write, and it is not called new.
#[test]
fn what_is_there_already_is_not_written_again() {
    let images = Images::new();
    let (one, two) = (released(&images.0[0]), released(&images.0[1]));
    let case = case(&images, true, "otadata names slot 1; slot 1 whole; slot 2 whole");
    let choices = [Choice::New(&one, "One"), Choice::New(&two, "Two")];
    let got = plan(
        &profile(),
        &case.report,
        &case.backup,
        &built(),
        Wish { choices, start: Some(0) },
        Data { known: &[], rules: "" },
    )
    .unwrap();
    assert!(writes(&got).iter().all(|w| w.part == Part::Record), "{:?}", got.anchors);
    assert_eq!(got.after[0].as_ref().unwrap().standing, Standing::Runs);
    assert_eq!(got.after[1].as_ref().unwrap().standing, Standing::Unnamed);
    assert!(got.goes.is_empty());
}

/// Two versions of one firmware that both stay are left to its own updates. One that the owner puts beside another is there to stay.
#[test]
fn one_firmware_in_two_versions_is_marked_only_if_the_owner_put_it_there() {
    let images = [firmware("1.0", 5000), firmware("1.1", 9000)];
    let new = released(&firmware("1.2", 9000));
    let reader = sold([Some(&images[0]), Some(&images[1])], [Some((1, u32::MAX)), None]);
    let set_up = |flash: &[u8], second| {
        let wish = Wish { choices: [Choice::Keep(Some("One")), second], start: Some(0) };
        let report = inside(&[profile()], "ESP32-S3", flash.to_vec());
        let got = plan(&profile(), &report, &backup(flash), &built(), wish, Data { known: &[], rules: "" }).unwrap();
        (got.apart, after(flash, writes(&got)))
    };
    let (apart, open) = set_up(&reader.flash, Choice::Keep(Some("Two")));
    assert!(!apart && open[0x8000..0x8C00] == installed_table()[..]);
    let (apart, _) = set_up(&open, Choice::Keep(Some("Spare")));
    assert!(!apart);
    for flash in [&reader.flash, &open] {
        let (apart, marked) = set_up(flash, Choice::New(&new, "Two"));
        assert!(apart && marked[0x8000..0x8C00] == marked_table()[..]);
        assert!(set_up(&marked, Choice::Keep(Some("Spare"))).0, "the mark stays");
    }
}

/// As after an erased record: the menu falls back to what each firmware says of itself.
#[test]
fn a_name_alone_is_written_also_where_no_record_is() {
    let images = [firmware("1.0", 5000), firmware("2.0", 9000)];
    let reader = sold([Some(&images[0]), Some(&images[1])], [Some((1, u32::MAX)), None]);
    let set_up = |flash: &[u8], first, second| {
        let wish = Wish { choices: [Choice::Keep(first), Choice::Keep(second)], start: Some(0) };
        let report = inside(&[profile()], "ESP32-S3", flash.to_vec());
        plan(&profile(), &report, &backup(flash), &built(), wish, Data { known: &[], rules: "" }).unwrap()
    };
    let mut flash = after(&reader.flash, writes(&set_up(&reader.flash, Some("One"), Some("Two"))));
    flash[0xFC_E000..0xFD_0000].fill(0xFF);
    let got = set_up(&flash, Some("Daily"), Some("Two"));
    assert!(writes(&got).iter().any(|w| w.part == Part::Record), "{:?}", writes(&got).len());
    let kept = set_up(&after(&flash, writes(&got)), None, None);
    assert_eq!(kept.after.map(|slot| slot.unwrap().name), ["Daily", "Two"]);
}

/// The first write is the record's then, and the next one marks the slots. What the menu may change says nothing of how far a list came,
/// unless it is just as it was before.
#[test]
fn a_new_name_is_not_taken_for_written_before_it_is() {
    let mut images = [firmware("1.0", 5000), firmware("2.0", 9000)];
    images[1][80..85].copy_from_slice(b"other"); // the name that it gives itself
    seal(&mut images[1]);
    let reader = sold([Some(&images[0]), Some(&images[1])], [Some((1, u32::MAX)), None]);
    let set_up = |flash: &[u8], first| {
        let wish = Wish { choices: [Choice::Keep(Some(first)), Choice::Keep(Some("Two"))], start: Some(0) };
        let report = inside(&[profile()], "ESP32-S3", flash.to_vec());
        plan(&profile(), &report, &backup(flash), &built(), wish, Data { known: &[], rules: "" }).unwrap()
    };
    let mut flash = after(&reader.flash, writes(&set_up(&reader.flash, "One")));
    flash[0x8000..0x8C00].copy_from_slice(&installed_table()); // as an earlier version of inkswitch left it
    let (got, saved) = (set_up(&flash, "Daily"), backup(&flash));
    let all = writes(&got);
    assert_eq!(all.iter().map(|w| w.part).collect::<Vec<_>>(), [Part::Record, Part::Table]);
    for done in 0..=all.len() {
        assert_eq!(got.steps.done(saved.before(), &after(&flash, &all[..done])), Some(done));
    }
    // The menu wrote its own in between. That looks as a cut in our write does, so ours is written again.
    assert_eq!(all[0].range(), 0xFC_E000..0xFD_0000);
    for sector in [0xFC_E000, 0xFC_F000] {
        let mut opened = after(&flash, &all[..1]);
        opened[sector..sector + 0x100].fill(0);
        assert_eq!(got.steps.done(saved.before(), &opened), Some(0), "{sector:#x}");
    }
}

#[test]
fn both_slots_can_get_the_same_file() {
    let images = Images::new();
    let file = released(&images.0[2]);
    for is_there in [false, true] {
        for otadata in ["names slot 1", "names slot 2"] {
            let case = case(&images, is_there, &format!("otadata {otadata}; slot 1 whole; slot 2 whole"));
            let choices = [Choice::New(&file, "Here"), Choice::New(&file, "There")];
            let got = plan(
                &profile(),
                &case.report,
                &case.backup,
                &built(),
                Wish { choices, start: Some(1) },
                Data { known: &[], rules: "" },
            )
            .unwrap();
            let mut flash = case.flash.clone();
            for write in writes(&got) {
                flash[write.range()].fill(0xFF);
                assert!(write.part == Part::Loader || write.part == Part::Table || starts(&flash, &images).is_some());
                write.apply(&mut flash);
            }
            assert!([FIRST, NEW_SECOND].iter().all(|at| flash[*at..].starts_with(&images.0[2])));
            assert_eq!(got.goes.len(), 2);
        }
    }
}

#[test]
fn an_update_on_trial_is_refused() {
    let images = Images::new();
    let [one, two, three, four] = &images.0;
    let new = [released(three), released(four)];
    for state in [0, 1] {
        let reader = sold([Some(one), Some(two)], [Some((1, 2)), Some((2, state))]);
        let choices = [Choice::New(&new[0], "Three"), Choice::New(&new[1], "Four")];
        let got = plan(
            &profile(),
            &reader.check().0,
            &backup(&reader.flash),
            &built(),
            Wish { choices, start: Some(0) },
            Data { known: &[], rules: "" },
        );
        assert_eq!(got.unwrap_err(), SetupRefusal::Install(InstallRefusal::OnTrial(1)));
    }
}

/// The version of the stock firmware that did not work after the menu, found by its sum and by what it says of itself.
#[test]
fn a_firmware_that_was_not_seen_to_work_is_neither_kept_nor_named() {
    let all = known();
    let why = all.iter().flat_map(|f| &f.not_seen_to_work).next().expect("releases.toml has one").clone();
    let mut image = firmware("stock", 0x3_0000);
    let (name, version) = (why.app_name.clone().unwrap(), why.version.clone());
    for (at, text) in [(48, &version), (80, &name)] {
        image[at..at + 32].fill(0);
        image[at..at + text.len()].copy_from_slice(text.as_bytes());
    }
    support::made::seal(&mut image);
    let mut by_sum = all.clone();
    let plain = firmware("nothing says so", 0x3_0000);
    let entry = by_sum.iter_mut().flat_map(|f| &mut f.not_seen_to_work).next().unwrap();
    entry.app_sha256 = Some(<sha2::Sha256 as sha2::Digest>::digest(&plain).into());

    let (other, three, four) = (firmware("two", 9000), firmware("three", 9000), firmware("four", 9000));
    let (three, four) = (released(&three), released(&four));
    for (bad, known, by_file) in [(&image, &all, false), (&plain, &by_sum, true)] {
        let with = |slots: [&[u8]; 2], first: bool, choices: [Choice; 2]| {
            let entries = if first { [Some((1, UNDEFINED)), None] } else { [None, Some((2, UNDEFINED))] };
            let reader = sold(slots.map(Some), entries);
            plan(
                &profile(),
                &reader.check().0,
                &backup(&reader.flash),
                &built(),
                Wish { choices, start: Some(1) },
                Data { known, rules: "" },
            )
        };
        let is_refused = |got: Result<Setup, SetupRefusal>, at: u8| match got {
            Err(SetupRefusal::NotSeenToWork { slot, is_that_file, version, way }) => {
                assert_eq!(is_that_file, by_file);
                assert_eq!((slot, version, way), (at, why.version.clone(), why.way.clone()));
            }
            other => panic!("{other:?}"),
        };
        let keep = Choice::Keep(Some("Stock"));
        is_refused(with([bad, &other], true, [keep, Choice::Keep(Some("Two"))]), 0);
        is_refused(with([&other, bad], false, [Choice::Keep(Some("Two")), keep]), 1);
        is_refused(with([&other, bad], true, [Choice::Keep(Some("Two")), keep]), 1);
        let came = released(bad);
        is_refused(with([&other, &other], true, [Choice::Keep(Some("Two")), Choice::New(&came, "Stock")]), 1);
        // In the second slot it runs until the first one is whole, and no record names it.
        let both = [Choice::New(&three, "Three"), Choice::New(&four, "Four")];
        assert!(with([&other, bad], false, both).is_ok());
        // In the first slot it is the anchor, until the second one is whole. No record names it.
        let got = with([bad, &other], true, both).unwrap();
        let parts: Vec<Part> = got.doubtful.iter().map(|i| writes(&got)[*i].part).collect();
        assert_eq!(parts, [Part::Table, Part::Choice(1)], "our loader starts it then");
        let (_, mut flash) = installed([false, true], 1);
        flash[RECORD..RECORD + 0x2000].fill(0xFF);
        flash[FIRST..FIRST + bad.len()].copy_from_slice(bad);
        let mut records = 0;
        for write in writes(&got) {
            write.apply(&mut flash);
            if let Some(record) = record(&flash) {
                records += 1;
                assert!(record.chosen == 1 || !flash[FIRST..].starts_with(bad), "a record names it");
            }
        }
        assert!(records > 1);
        // The same where inkswitch is there, with the slot that runs.
        let (_, mut there) = installed([true, true], 0);
        there[FIRST..FIRST + bad.len()].copy_from_slice(bad);
        there[RECORD..RECORD + 0x2000].fill(0xFF);
        let report = inside(&[profile()], "ESP32-S3", there.clone());
        let got = plan(
            &profile(),
            &report,
            &backup(&there),
            &built(),
            Wish { choices: both, start: Some(0) },
            Data { known, rules: "" },
        )
        .unwrap();
        assert_eq!(got.doubtful.first(), Some(&0));
        assert!(got.doubtful.iter().all(|i| got.anchors[*i].is_some_and(|a| a.slot == 0)), "{:?}", got.doubtful);
        for write in writes(&got) {
            write.apply(&mut there);
            let names_it = record(&there).is_some_and(|r| r.chosen == 0) && there[FIRST..].starts_with(bad);
            assert!(!names_it, "a record names it");
        }
    }
}

/// Cut anywhere, a second run goes on at the write that was cut and ends in the same flash, although a firmware changed its
/// settings in between, and the menu app its record.
#[test]
fn a_run_after_a_cut_ends_in_the_same_flash() {
    let images = Images::new();
    let new = [released(&images.0[2]), released(&images.0[3])];
    let cases = [
        (false, "otadata names slot 1; slot 1 whole; slot 2 whole", [true, true], 0),
        (false, "otadata names slot 2; slot 1 empty; slot 2 whole", [false, true], 1),
        (true, "otadata names slot 2; slot 1 whole; slot 2 whole", [true, true], 1),
        (true, "otadata names slot 1; slot 1 whole; slot 2 empty", [false, true], 1),
        (false, "otadata names slot 2; slot 1 damaged; slot 2 damaged", [true, true], 1),
        (false, "otadata names slot 1; slot 1 damaged; slot 2 empty", [false, true], 1),
        (true, "otadata names slot 1; slot 1 empty; slot 2 damaged", [true, true], 1),
        (true, "otadata names nothing; slot 1 empty; slot 2 empty", [true, false], 0),
    ];
    for (is_there, text, pair, start) in cases {
        let case = case(&images, is_there, text);
        let got = planned(&case, [pair[0].then_some(&new[0]), pair[1].then_some(&new[1])], start).unwrap();
        let all = writes(&got);
        let end = support::made::after(&case.flash, all);
        assert_eq!(got.steps.done(case.backup.before(), &case.flash), Some(0), "{text}");
        assert_eq!(got.steps.done(case.backup.before(), &end), Some(all.len()), "{text}");
        let table = all.iter().position(|w| w.part == Part::Table);
        for n in 0..all.len() {
            let before = support::made::after(&case.flash, &all[..n]);
            for cut in [0, 16, all[n].bytes.len() / 2] {
                let mut flash = before.clone();
                flash[all[n].range()].fill(0xFF);
                let at = all[n].range().start;
                flash[at..at + cut].copy_from_slice(&all[n].bytes[..cut]);
                flash[0x9000..0x9100].fill(0);
                // The menu opens as soon as the table is there, and writes its record.
                let menu_opens = table.is_none_or(|table| n > table);
                if menu_opens {
                    flash[RECORD + 0x1000..RECORD + 0x1010].fill(0);
                }
                let done =
                    got.steps.done(case.backup.before(), &flash).unwrap_or_else(|| panic!("{text}: {n} at {cut}"));
                // The menu may write the record at any time, so a run may pass over ours, which a later one sets right, or write it
                // again. Nothing else is passed over or done twice.
                let is_whole = flash[all[n].range()] == all[n].bytes[..];
                let between = if done < n { &all[done..n] } else { &all[(n + usize::from(is_whole)).min(done)..done] };
                assert!(between.iter().all(|w| w.part == Part::Record), "{text}: {done}, {n} at {cut}");
                let mut again = support::made::after(&flash, &all[done..]);
                again[0x9000..0x9100].copy_from_slice(&end[0x9000..0x9100]);
                assert!(again == end, "{text}: write {n} cut at {cut}");
            }
        }
    }
}

fn plan_without_start(case: &Case, choices: [Choice; 2]) -> Result<Setup, SetupRefusal> {
    let wish = Wish { choices, start: None };
    plan(&profile(), &case.report, &case.backup, &built(), wish, Data { known: &[], rules: "" })
}

/// The firmware that starts now still does, wherever it ends up.
#[test]
fn without_a_word_what_starts_now_starts_afterwards() {
    let images = Images::new();
    let (three, four) = (released(&images.0[2]), released(&images.0[3]));
    let (one, two) = (Choice::Keep(Some("One")), Choice::Keep(Some("Two")));
    let (first, second) = (Choice::New(&three, "Three"), Choice::New(&four, "Four"));
    for is_there in [false, true] {
        let all = cases(&images, is_there);
        let case = |text: &str| all.iter().find(|c| c.text == text).unwrap();
        for (text, choices, start) in [
            ("otadata names slot 1; slot 1 whole; slot 2 whole", [one, two], 0),
            ("otadata names slot 2; slot 1 whole; slot 2 whole", [one, two], 1),
            ("otadata names slot 2; slot 1 whole; slot 2 whole", [first, two], 1),
            // The one that starts goes, so the one that stays is taken, and not the new one.
            ("otadata names slot 2; slot 1 whole; slot 2 whole", [one, second], 0),
            ("otadata names slot 1; slot 1 whole; slot 2 whole", [first, two], 1),
            // The slot that otadata names holds nothing that starts.
            ("otadata names slot 1; slot 1 damaged; slot 2 whole", [first, two], 1),
            // What starts is the version before, not the one that was undone.
            ("otadata names slot 1, and slot 2 was undone; slot 1 whole; slot 2 whole", [one, second], 0),
        ] {
            let case = case(text);
            let got = plan_without_start(case, choices).unwrap();
            assert_eq!(got.start, start, "{text}, inkswitch there: {is_there}");
            hold(case, &got, &images, text);
        }
        let case = case("otadata names slot 2; slot 1 whole; slot 2 whole");
        assert_eq!(plan_without_start(case, [first, second]).unwrap_err(), SetupRefusal::NoStart);
    }
    // It moves, because the first slot is empty and has to start meanwhile.
    let case = case(&images, false, "otadata names slot 2; slot 1 empty; slot 2 whole");
    for choices in [[one, two], [one, second]] {
        let got = plan_without_start(&case, choices).unwrap();
        assert_eq!((got.start, got.after[0].as_ref().unwrap().standing), (0, Standing::Copied));
        hold(&case, &got, &images, "it moves");
    }
}

/// With one new firmware nobody has to say which one starts: one that was there does, or the new one where none was, or there is no
/// list at all.
#[test]
fn one_new_firmware_never_leaves_the_start_open() {
    let images = Images::new();
    let three = released(&images.0[2]);
    let (new, keep) = (Choice::New(&three, "Three"), Choice::Keep(Some("Kept")));
    for case in [false, true].iter().flat_map(|is_there| cases(&images, *is_there)) {
        for choices in [[new, keep], [keep, new]] {
            match plan_without_start(&case, choices) {
                Ok(got) => {
                    let standing = got.after.each_ref().map(|slot| slot.as_ref().map(|s| s.standing));
                    let is_new = standing[usize::from(got.start)] == Some(Standing::New);
                    assert_eq!(is_new, !case.slots.contains(&"whole"), "{}", case.text);
                    let at_once = [Standing::Runs, Standing::Copied].map(|s| standing.contains(&Some(s)));
                    assert_ne!(at_once, [true, true], "{}", case.text);
                }
                Err(why) => assert_ne!(why, SetupRefusal::NoStart, "{}", case.text),
            }
        }
    }
}

/// What did not start before is named nowhere, although the record knew both.
#[test]
fn a_damaged_firmware_that_stays_is_not_named() {
    let images = Images::new();
    let new = released(&images.0[2]);
    let (_, mut flash) = installed([true, true], 1);
    assert_eq!(record(&flash).unwrap().slots.map(|s| s.name), ["One", "Two"]);
    for at in [FIRST, NEW_SECOND] {
        flash[at + 0x1000] ^= 1;
    }
    let report = inside(&[profile()], "ESP32-S3", flash.clone());
    for slot in [0, 1] {
        let mut choices = [Choice::Keep(None); 2];
        choices[slot] = Choice::New(&new, "Three");
        let set_up = |start| {
            let wish = Wish { choices, start };
            plan(&profile(), &report, &backup(&flash), &built(), wish, Data { known: &[], rules: "" })
        };
        let other = u8::try_from(1 - slot).unwrap();
        assert_eq!(set_up(Some(other)).unwrap_err(), SetupRefusal::NothingToStart(other));
        let got = set_up(None).unwrap();
        assert_eq!((usize::from(got.start), &got.broken[..], got.goes.len()), (slot, &[0, 1][..], 0));
        assert_eq!(got.after[1 - slot], None);
        let end = after(&flash, writes(&got));
        let record = record(&end).unwrap();
        assert_eq!((usize::from(record.chosen), record.slots[slot].name.as_str()), (slot, "Three"));
        assert_eq!(record.slots[1 - slot].name, "");
        assert_eq!(named(&end), u32::try_from(slot).ok());
    }
}

/// Such an update can never say that it works, because it does not start. The end is on trial no more.
#[test]
fn an_update_on_trial_that_is_not_whole_stops_nothing_where_nothing_starts() {
    let images = Images::new();
    let new = [released(&images.0[2]), released(&images.0[3])];
    for is_there in [false, true] {
        for (slot, entries) in [(1, [Some((1, 2)), Some((2, 1))]), (0, [Some((3, 0)), Some((2, 2))])] {
            let case = &mut case(&images, is_there, "otadata names nothing; slot 1 damaged; slot 2 empty");
            for (at, (sequence, state)) in [OTADATA, OTADATA + 0x1000].into_iter().zip(entries.map(Option::unwrap)) {
                case.flash[at..at + 32].copy_from_slice(&entry(sequence, state));
            }
            case.backup = backup(&case.flash);
            let none = plan_without_start(case, [Choice::Keep(None); 2]);
            assert_eq!(none.unwrap_err(), SetupRefusal::Install(InstallRefusal::NoFirmware));
            for (pair, start) in [([true, false], 0), ([false, true], 1), ([true, true], 0), ([true, true], 1)] {
                let files = [pair[0].then_some(&new[0]), pair[1].then_some(&new[1])];
                let got = planned(case, files, start).unwrap();
                let text = format!("on trial in {slot}, new {pair:?}, start {start}, inkswitch there: {is_there}");
                hold(case, &got, &images, &text);
                let end = after(&case.flash, writes(&got));
                assert_eq!(named(&end), Some(u32::from(start)), "{text}");
                let sequence = |at: usize| u32::from_le_bytes(end[at..at + 4].try_into().unwrap());
                let last = [OTADATA, OTADATA + 0x1000].into_iter().max_by_key(|at| sequence(*at)).unwrap();
                assert_eq!(end[last + 24..last + 28], [0xFF; 4], "{text}: on trial");
            }
        }
    }
}

/// A run that was cut had other files. What it left whole is in no backup.
#[test]
fn what_no_backup_has_is_told() {
    let images = Images::new();
    let new = [released(&images.0[2]), released(&images.0[3])];
    let other = [released(&firmware("five", 9000)), released(&firmware("six", 9000))];
    let choices = [Choice::New(&new[0], "Three"), Choice::New(&new[1], "Four")];
    for is_there in [false, true] {
        let case = case(&images, is_there, "otadata names slot 1; slot 1 whole; slot 2 whole");
        let got = plan(
            &profile(),
            &case.report,
            &case.backup,
            &built(),
            Wish { choices, start: Some(0) },
            Data { known: &[], rules: "" },
        )
        .unwrap();
        let mut flash = case.flash.clone();
        for write in writes(&got) {
            let there = |files: [Option<&Released>; 2], flash: &[u8]| -> Vec<u8> {
                unsaved(&profile(), &case.backup, files, flash, "").iter().map(|h| h.slot).collect()
            };
            write.apply(&mut flash);
            assert_eq!(there([Some(&new[0]), Some(&new[1])], &flash), [0; 0], "these are at hand");
            let left: Vec<u8> = (0..)
                .zip([FIRST, NEW_SECOND].into_iter().zip(&images.0[2..]))
                .filter(|(_, (at, image))| flash[*at..].starts_with(image))
                .map(|(slot, _)| slot)
                .collect();
            assert_eq!(there([Some(&other[0]), Some(&other[1])], &flash), left);
        }
    }
}

#[test]
fn a_reader_is_refused_before_its_backup() {
    let mut reader = Reader::installed();
    reader.flash[0..16].fill(0);
    let cut = reader.check().0;
    assert_eq!(fits(&cut, false), Err(SetupRefusal::Partly));
    assert_eq!(fits(&cut, true), Ok(()));
    let mut reader = Reader::as_sold();
    assert_eq!(fits(&reader.check().0, false), Ok(()));
    reader.flash[0..16].fill(0);
    assert_eq!(fits(&reader.check().0, false), Err(SetupRefusal::Install(InstallRefusal::NoLoader)));
    reader.flash[0x8000..0x8100].fill(0);
    assert_eq!(fits(&reader.check().0, true), Err(SetupRefusal::Install(InstallRefusal::Checked)));
}

/// The reader has another build of inkswitch than the installer. A set-up leaves its loader and its menu app, and an update brings them.
#[test]
fn another_build_of_inkswitch_is_left_to_an_update() {
    let images = Images::new();
    let three = released(&images.0[2]);
    let case = case(&images, true, "otadata names slot 1; slot 1 whole; slot 2 whole");
    let parts = |writes: &[Write]| writes.iter().map(|w| w.part).collect::<Vec<_>>();

    let update = inkswitch_core::update::plan(&profile(), &case.backup, &newer(), "").unwrap();
    assert_eq!(parts(update.steps.writes("yes").unwrap())[..2], [Part::Menu, Part::Loader]);

    let choices = [Choice::Keep(Some("One")), Choice::New(&three, "Three")];
    let wish = Wish { choices, start: Some(0) };
    let got = plan(&profile(), &case.report, &case.backup, &newer(), wish, Data { known: &[], rules: "" }).unwrap();
    assert_eq!(parts(writes(&got)), [Part::Firmware(1), Part::Record]);
}
