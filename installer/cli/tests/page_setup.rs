//! What the page is led through for a set-up, and what `inkswitch setup` leaves on the same reader.
#![cfg(all(unix, feature = "untried"))]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod bench;
mod sent;
#[path = "../../core/tests/support/mod.rs"]
mod support;

use std::fs;

use bench::{port, Bench};
use inkswitch::End;
use inkswitch_core::backup::{Description, Hashes};
use inkswitch_web::{names, Check, Choices, File, Lists, Next, Plan, Work};
use sent::{made, sent, ADDRESS};
use support::made::{built, firmware, firmware_of, installed, package, sold, FIRST, NEW_SECOND};
use support::{profile, Reader};

const BLOCK: usize = 0x1_0000;

fn checked(reader: &Reader) -> Check {
    let model = inkswitch_web::models().unwrap().into_iter().find(|m| m.works).unwrap();
    let mut check = Check::new(&model.brand, &model.name).unwrap();
    let answer = |check: &mut Check| {
        while let Some(question) = check.next() {
            check.answer(sent(reader, &question));
        }
    };
    answer(&mut check);
    check.look_closer();
    answer(&mut check);
    check.compare(&Lists::new(&model.brand, &model.name).unwrap());
    check
}

fn description(flash: &[u8]) -> String {
    let made = |text: &str| text.to_owned();
    Description {
        model: profile().model,
        chip: made("ESP32-S3"),
        revision: made("v0.2"),
        mac: made("02:00:00:00:00:ab"),
        date: made("2027-01-31"),
        esptool: made("a test"),
        hashes: Hashes::of(flash),
    }
    .to_text()
}

/// A plan, with the names that the page suggests. `None` for a slot keeps what is there, and a name that nobody knows is `Mine`.
fn planned(reader: &Reader, files: [Option<&[u8]>; 2]) -> (Result<Plan, String>, [String; 2]) {
    let check = checked(reader);
    let [first, second] = files.map(|file| {
        file.map(|bytes| {
            let file = check.file(bytes);
            assert_eq!(file.refusal, None);
            file
        })
    });
    let says = |text: fn(&File) -> Option<String>| {
        [&first, &second].map(|file| file.as_ref().and_then(text).unwrap_or_default()).to_vec()
    };
    let names = names(&check, says(|file| file.name.clone()), says(|file| file.version.clone()));
    let mut choices = Choices::new(first, second);
    let [first, second] =
        [0, 1].map(|i| if names[i].is_empty() { ["Mine", "Yours"][i].to_owned() } else { names[i].clone() });
    assert_eq!(choices.call(&check, &first, &second), None);
    let built = built();
    let plan = check.set_up(reader.flash.clone(), &description(&reader.flash), built.loader, built.menu, &choices);
    (plan, [first, second])
}

/// How a run ends: the last word of the rules, each write with where it began, and the ranges that were open.
struct Ended {
    end: Next,
    writes: Vec<(u32, u32)>,
}

/// Does what the page does. `cut` is the piece that breaks off after a quarter of it.
fn go(work: &mut Work, reader: &mut Reader, cut: Option<usize>) -> Ended {
    let (mut writes, mut open) = (Vec::new(), None);
    loop {
        let next = work.next().unwrap();
        assert_eq!(work.next().as_ref(), Some(&next), "the same one until it is answered");
        let range =
            next.offset as usize..next.offset as usize + if next.kind == "word" { 0 } else { next.length as usize };
        match next.kind.as_str() {
            "word" => {
                let at = ADDRESS.iter().position(|a| *a == next.offset).unwrap();
                work.word(Some([0xAB_u32, 0x0200][at].to_le_bytes().to_vec()));
            }
            "ready" => {
                let pairs = work.ranges();
                open = Some(pairs.chunks(2).map(|p| p[0]..p[0] + p[1]).collect::<Vec<_>>());
                work.done();
            }
            "compare" => {
                let bytes = work.bytes();
                assert_eq!(bytes.len(), range.len());
                work.holds(reader.flash[range] == bytes);
            }
            "read" => work.read(reader.flash[range].to_vec()),
            "write" => {
                assert_eq!((next.source.as_deref(), next.tries), (Some("list"), 3));
                assert!(next.offset.is_multiple_of(0x1000) && next.length.is_multiple_of(0x1000));
                assert!(next.length as usize <= BLOCK && next.done + next.length <= next.all);
                let is_open = |r: &std::ops::Range<u32>| r.start <= next.offset && next.offset + next.length <= r.end;
                assert!(open.as_ref().unwrap().iter().any(is_open), "{next:?} was not announced");
                let bytes = work.bytes();
                assert_eq!(bytes.len(), range.len());
                reader.flash[range.clone()].fill(0xFF);
                if cut == Some(writes.len()) {
                    let quarter = range.len() / 4;
                    reader.flash[range.start..range.start + quarter].copy_from_slice(&bytes[..quarter]);
                    work.failed("the cable is out");
                } else {
                    reader.flash[range].copy_from_slice(&bytes);
                    work.done();
                }
                writes.push((next.number, next.offset));
            }
            _ => return Ended { end: next, writes },
        }
    }
}

/// `inkswitch setup` with the same files and names.
fn by_command(reader: &Reader, files: [Option<&[u8]>; 2], names: &[String; 2]) -> Vec<u8> {
    let mut bench = Bench::new(reader);
    let path = |name: &str| bench.folder.join(name).to_str().unwrap().to_owned();
    fs::create_dir(path("build")).unwrap();
    fs::write(path("build/bootloader.bin"), built().loader).unwrap();
    fs::write(path("build/inkswitch_menu.bin"), built().menu).unwrap();
    let mut args = vec!["--backup".to_owned(), path("new.bin"), "--build".to_owned(), path("build")];
    for ((slot, file), name) in ["first", "second"].iter().zip(files).zip(names) {
        let what = file.map_or_else(
            || "keep".to_owned(),
            |bytes| {
                fs::write(path(slot), bytes).unwrap();
                path(slot)
            },
        );
        args.extend([format!("--{slot}"), what, format!("--{slot}-name"), name.clone()]);
    }
    if files.iter().all(Option::is_some) {
        args.extend(["--start".to_owned(), "1".to_owned()]);
    }
    "yes\n".clone_into(&mut bench.typed);
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let (end, out, _) = bench.run("setup", &[port("/dev/reader")], &args);
    assert_eq!(end, End::Success, "{out}");
    fs::read(bench.folder.join("flash")).unwrap()
}

/// The reader as sold with one firmware, with two after its own update, and with inkswitch, each running from either slot. And
/// readers on which nothing starts.
fn starts() -> Vec<(&'static str, Reader)> {
    let (one, two) = (firmware_of("one", "1", 0x3_0000), firmware_of("two", "2", 0x5_0000));
    let there = |chosen| {
        let mut reader = Reader::as_sold();
        reader.flash = installed([true, true], chosen).1;
        reader
    };
    let mut damaged = [one.clone(), two.clone()];
    damaged.iter_mut().for_each(|image| image[0x1_0000] ^= 1);
    let mut nothing = there(1);
    for at in [FIRST, NEW_SECOND] {
        nothing.flash[at + 0x1000] ^= 1;
    }
    let all = [
        ("one in the first slot", sold([Some(&one), None], [Some((1, 2)), None])),
        ("one in the second slot", sold([None, Some(&two)], [Some((2, 2)), None])),
        ("two, the first runs", sold([Some(&one), Some(&two)], [Some((8, 2)), Some((9, 2))])),
        ("two, the second runs", sold([Some(&one), Some(&two)], [Some((7, 2)), Some((8, 2))])),
        ("inkswitch, the first runs", there(0)),
        ("inkswitch, the second runs", there(1)),
        ("nothing, both empty", sold([None, None], [None, None])),
        ("nothing, both damaged", sold([Some(&damaged[0]), Some(&damaged[1])], [Some((7, 2)), Some((8, 2))])),
        ("inkswitch, nothing runs", nothing),
    ];
    all.map(|(name, reader)| (name, made(reader, |_| {}))).to_vec()
}

/// Each start and each choice on it, the starts side by side.
fn each(test: impl Fn(&str, &Reader, [Option<&[u8]>; 2]) + Sync) {
    let (new, test) = (new(), &test);
    std::thread::scope(|all| {
        for (name, reader) in starts() {
            for files in wanted(name, &new) {
                let reader = reader.clone();
                all.spawn(move || test(name, &reader, files));
            }
        }
    });
}

fn new() -> [Vec<u8>; 2] {
    [firmware_of("three", "3", 0x2_0000), firmware_of("four", "4", 0x4_0000)]
}

/// Which slots get a new firmware on this reader. One of a reader with a single firmware goes into the slot that is free.
fn wanted<'a>(name: &str, [three, four]: &'a [Vec<u8>; 2]) -> Vec<[Option<&'a [u8]>; 2]> {
    let (first, second, both) =
        ([Some(&three[..]), None], [None, Some(&three[..])], [Some(&three[..]), Some(&four[..])]);
    match name {
        "one in the first slot" => vec![second, both],
        "one in the second slot" => vec![first, both],
        _ => vec![first, second, both],
    }
}

#[test]
fn the_page_and_the_command_leave_the_same_flash() {
    each(|name, reader, files| {
        let (plan, names) = planned(reader, files);
        let mut on_page = reader.clone();
        let ended = go(&mut plan.unwrap().begin("yes").unwrap(), &mut on_page, None);
        assert_eq!(ended.end.kind, "done", "{name}: {:?}", ended.end);
        let is_new = files.map(|f| f.is_some());
        assert!(on_page.flash == by_command(reader, files, &names), "{name}, new {is_new:?}");
        for place in [0x9000..0xE000, 0xFD_0000..0x100_0000] {
            assert!(on_page.flash[place.clone()] == reader.flash[place], "{name}: the owner's settings changed");
        }
    });
}

/// The list says what is there afterwards, and the flash has just that.
#[test]
fn the_list_is_what_the_reader_gets() {
    each(|name, reader, files| {
        let (plan, names) = planned(reader, files);
        let plan = plan.unwrap();
        assert!(plan.can_begin() && plan.restored().is_none());
        let sets = plan.sets().unwrap();
        let mut on_page = reader.clone();
        assert_eq!(go(&mut plan.begin("yes").unwrap(), &mut on_page, None).end.kind, "done");
        let mut left = checked(&on_page).overview().unwrap();
        left.slots.iter_mut().for_each(|slot| slot.is_left = false); // only the look at a reader says it
        assert_eq!(left, sets.overview, "{name}");
        let is_nothing = name.contains("nothing");
        for (slot, after) in sets.after.iter().enumerate() {
            if is_nothing && files[slot].is_none() {
                assert_eq!(after.name, None, "{name}: a slot without a whole firmware is named");
                continue;
            }
            assert_eq!(after.name.as_ref(), Some(&names[slot]), "{name}");
            assert_eq!(after.comes, if files[slot].is_some() { "new" } else { "stays" }, "{name}");
            assert_eq!(after.tried, "unknown");
        }
        assert!(sets.overview.slots[usize::from(sets.start)].starts, "{name}");
        assert_eq!(sets.comes, !name.starts_with("inkswitch"));
        assert_eq!(sets.apart, sets.after.iter().all(|after| after.name.is_some()), "{name}");
        assert!(sets.shared.is_none());
        let there = checked(reader).overview().unwrap().slots.iter().filter(|s| s.holds == "whole").count();
        let goes = if is_nothing { 0 } else { there + files.iter().flatten().count() - 2 };
        assert_eq!(sets.goes.len(), goes, "{name}");
    });
}

#[test]
fn a_kept_firmware_starts_or_the_only_one_and_with_two_new_ones_the_first() {
    each(|name, reader, files| {
        let start = planned(reader, files).0.unwrap().sets().unwrap().start;
        let is_wanted = |file: &Option<&[u8]>| file.is_some() == name.contains("nothing");
        let wanted = if files.iter().all(Option::is_some) { 0 } else { files.iter().position(is_wanted).unwrap() };
        assert_eq!(usize::from(start), wanted, "{name}");
    });
}

/// What the list says of a cut is what a cut leaves: the slot that otadata names holds that firmware, whole.
#[test]
fn a_cut_leaves_what_the_list_says() {
    each(|name, reader, files| {
        let cuts = planned(reader, files).0.unwrap().sets().unwrap().cuts;
        assert_eq!(cuts[0].from, 1);
        assert!(cuts.windows(2).all(|two| two[1].from == two[0].to + 1), "{name}: {cuts:?}");
        let mut whole = reader.clone();
        let all = go(&mut planned(reader, files).0.unwrap().begin("yes").unwrap(), &mut whole, None).writes;
        assert_eq!(cuts.last().unwrap().to, all.last().unwrap().0);
        assert_eq!(cuts[0].standing == "none" && cuts[0].nothing, name.contains("nothing"), "{name}: {cuts:?}");
        // The first piece of each write, and the last.
        let edge = |i: &usize| *i == 0 || all[*i].0 != all[i - 1].0 || all.get(i + 1).is_none_or(|n| n.0 != all[*i].0);
        for at in (0..all.len()).filter(edge) {
            let mut cut = reader.clone();
            let ended = go(&mut planned(reader, files).0.unwrap().begin("yes").unwrap(), &mut cut, Some(at));
            let says = cuts.iter().find(|c| (c.from..=c.to).contains(&all[at].0)).unwrap();
            let state = if says.nothing { "may-not-start" } else { "starts" };
            assert_eq!((ended.end.kind.as_str(), ended.end.state.as_deref()), ("stopped", Some(state)), "{name}");
            assert_eq!(ended.writes.len(), at + 1, "it goes on after a failure");
            assert_eq!(ended.end.why.as_deref(), Some("the cable is out"));
        }
    });
}

/// Nothing is written if the reader is not as it was saved: another one, or one that a firmware changed in between.
#[test]
fn a_reader_that_changed_is_left_alone() {
    let new = new();
    let (_, reader) = starts().swap_remove(2);
    let files = [None, Some(&new[0][..])];
    for change in [0xE000, 0x1_0100, 0x7F_0100] {
        let mut other = reader.clone();
        other.flash[change] ^= 1;
        let before = other.flash.clone();
        let ended = go(&mut planned(&reader, files).0.unwrap().begin("yes").unwrap(), &mut other, None);
        assert_eq!(
            (ended.end.kind.as_str(), ended.end.state.as_deref()),
            ("stopped", Some("untouched")),
            "{change:#x}"
        );
        assert!(ended.writes.is_empty() && other.flash == before);
    }
    let mut work = planned(&reader, files).0.unwrap().begin("yes").unwrap();
    work.next();
    work.word(Some([1, 2, 3, 4].to_vec()));
    work.next();
    work.word(Some([1, 2, 0, 0].to_vec()));
    let end = work.next().unwrap();
    assert_eq!((end.kind.as_str(), end.state.as_deref()), ("stopped", Some("untouched")));
    assert!(planned(&reader, files).0.unwrap().begin("no").is_none());
}

/// Two writes far apart leave what is between them closed.
#[test]
fn only_what_is_written_is_open() {
    let new = new();
    let (_, reader) = starts().swap_remove(4);
    let mut work = planned(&reader, [None, Some(&new[0])]).0.unwrap().begin("yes").unwrap();
    let ranges = work.ranges();
    let pairs: Vec<(u32, u32)> = ranges.chunks(2).map(|p| (p[0], p[0] + p[1])).collect();
    assert!(pairs.len() > 1 && pairs.windows(2).all(|two| two[0].1 < two[1].0), "{pairs:x?}");
    let is_open = |at: u32| pairs.iter().any(|(from, to)| (*from..*to).contains(&at));
    assert!(is_open(0x7B_0000) && !is_open(0x1_0000) && !is_open(0x9000) && !is_open(0) && !is_open(0xFD_0000));
    let mut on_page = reader.clone();
    assert_eq!(go(&mut work, &mut on_page, None).end.kind, "done");
    for (at, (was, is)) in reader.flash.iter().zip(&on_page.flash).enumerate() {
        assert!(was == is || is_open(u32::try_from(at).unwrap()), "{at:#x} changed");
    }
}

#[test]
fn what_cannot_be_set_up_is_refused_before_the_yes() {
    let new = new();
    let (_, reader) = starts().swap_remove(2);
    let check = checked(&reader);
    let built = built();
    let set = |flash: &[u8], description: &str, loader: &[u8], choices: &Choices| {
        let menu = built.menu.clone();
        check.set_up(flash.to_vec(), description, loader.to_vec(), menu, choices).map(|_| ()).unwrap_err()
    };
    let mut choices = Choices::new(None, Some(check.file(&new[0])));
    let called = names(&check, vec![String::new(), "three".to_owned()], vec![String::new(); 2]);
    assert_eq!(called, ["one", "three"]);
    assert!(choices.call(&check, "One", "One").unwrap().contains("same name"));
    assert!(choices.call(&check, "One", "").is_some() && choices.call(&check, "One", &"x".repeat(33)).is_some());
    assert_eq!(choices.call(&check, "One", "Two"), None);
    let right = description(&reader.flash);
    assert!(set(&reader.flash[1..], &right, &built.loader, &choices).contains("bytes"));
    assert!(!set(&reader.flash, &right, b"no loader", &choices).is_empty());
    let trial = made(sold([Some(&new[0]), Some(&new[1])], [Some((7, 2)), Some((8, 0))]), |_| {});
    assert!(planned(&trial, [Some(&new[0]), None]).0.is_err());
}

/// Nothing on it can start, and no firmware was given.
#[test]
fn a_reader_without_a_firmware_needs_one() {
    for (name, reader) in starts().into_iter().filter(|(name, _)| name.contains("nothing")) {
        assert_eq!(checked(&reader).overview().unwrap().against, None, "{name}: a new one can come");
        assert_eq!(planned(&reader, [None, None]).0.err().as_deref(), Some("neither slot holds a whole firmware"));
    }
}

/// The app of a full package goes into the slot, and nothing else of it.
#[test]
fn a_package_leaves_the_same_as_its_app() {
    let app = firmware("a library's", 0x2_0000);
    let (_, reader) = starts().swap_remove(0);
    let left = [app.clone(), package(&app)].map(|file| {
        let mut on_page = reader.clone();
        let plan = planned(&reader, [None, Some(&file)]).0.unwrap();
        assert_eq!(go(&mut plan.begin("yes").unwrap(), &mut on_page, None).end.kind, "done");
        on_page.flash
    });
    assert!(left[0] == left[1]);
}

/// By what the images say of themselves: how far a version was tried, whether a later one was seen, and what the two share.
#[test]
fn the_list_says_what_is_known_of_the_two() {
    let of = |text: &str| firmware_of("arduino-lib-builder", &format!("{text}\0"), 0x2_0000);
    let sets = |there: &str, new: &str| {
        let reader = made(sold([Some(&of(there)), None], [Some((1, 2)), None]), |_| {});
        let (plan, names) = planned(&reader, [None, Some(&of(new))]);
        (plan.unwrap().sets().unwrap(), names)
    };
    let (known, names) = sets("CrossPoint version: 2.1.0", "CrossInk-ESP32-2.1.0");
    assert_eq!(names, ["CrossPoint", "CrossInk"]);
    assert!(known
        .after
        .iter()
        .all(|a| a.tried.starts_with("version-") && a.older_than.is_none() && a.update.is_some()));
    let shared = known.shared.unwrap();
    assert_eq!((shared.flash_from.as_str(), shared.card_from.as_str()), ("source", "emulator"));
    assert!(known.apart && known.pair.is_none());

    // An older one beside a later one of the same firmware, which nobody saw under inkswitch.
    let (older, names) = sets("CrossPoint version: 2.1.0", "CrossPoint version: 2.0.0");
    assert_eq!(names, ["CrossPoint", "CrossPoint 2.0.0"]);
    let new = &older.after[1];
    assert_eq!((new.tried.as_str(), new.older_than.as_deref()), ("never", Some("2.1.0")));
    assert!(older.shared.is_none());

    // A later one on the reader counts, also if nobody saw that one either.
    let (later, _) = sets("CrossPoint version: 9.2.0", "CrossPoint version: 9.1.0");
    assert_eq!((later.after[1].tried.as_str(), later.after[1].older_than.as_deref()), ("newer", Some("9.2.0")));
}
