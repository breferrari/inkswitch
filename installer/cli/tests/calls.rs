//! Every call to esptool, as a record: what it is told, in which order, and which bytes it gets. The files in `calls/` are the
//! record. `RECORD=1 cargo test -p inkswitch --test calls` writes them anew, and the difference in git then shows what changed.
#![cfg(unix)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod bench;
#[path = "../../core/tests/support/mod.rs"]
mod support;

use std::collections::HashMap;
use std::fmt::Write;
use std::path::Path;
use std::{env, fs, thread};

use bench::{port, Bench};
use inkswitch::End;
use support::made::{built, firmware, installed, newer, sold};
use support::Reader;

/// One command on one reader. `prepare` puts its files into the folder and gives its arguments, where `@` is the folder.
struct Case {
    title: &'static str,
    reader: fn() -> Reader,
    prepare: fn(&Bench) -> Vec<&'static str>,
}

fn two() -> Reader {
    sold([Some(&firmware("one", 5000)), Some(&firmware("two", 9000))], [Some((7, 2)), Some((8, 2))])
}

fn with_inkswitch() -> Reader {
    let mut reader = Reader::as_sold();
    reader.flash = installed([true, true], 0).1;
    reader
}

fn backup(bench: &Bench) {
    let file = bench.folder.join("reader.bin");
    let (end, out, _) = bench.run("backup", &[port("/dev/reader")], &[file.to_str().unwrap()]);
    assert_eq!(end, End::Success, "{out}");
}

fn build(bench: &Bench, built: &inkswitch_core::install::Built) {
    fs::create_dir(bench.folder.join("build")).unwrap();
    fs::write(bench.folder.join("build/bootloader.bin"), &built.loader).unwrap();
    fs::write(bench.folder.join("build/inkswitch_menu.bin"), &built.menu).unwrap();
}

fn install(bench: &Bench) -> Vec<&'static str> {
    backup(bench);
    build(bench, &built());
    vec!["--backup", "@/reader.bin", "--build", "@/build"]
}

fn image(bench: &Bench) {
    fs::write(bench.folder.join("three.bin"), firmware("three", 0x2_0000)).unwrap();
}

#[test]
fn installs() {
    record(
        "install",
        &[
            Case {
                title: "two firmwares",
                reader: two,
                prepare: |b| [install(b), vec!["--name", "One", "--name", "Two"]].concat(),
            },
            Case {
                title: "one firmware, in the second slot",
                reader: || sold([None, Some(&firmware("two", 9000))], [None, Some((2, u32::MAX))]),
                prepare: |b| [install(b), vec!["--name", "Two"]].concat(),
            },
        ],
    );
}

#[test]
fn additions() {
    record(
        "add",
        &[
            Case {
                title: "into the slot that is not chosen",
                reader: with_inkswitch,
                prepare: |b| {
                    image(b);
                    vec!["@/three.bin", "--backup", "@/new.bin", "--name", "Three"]
                },
            },
            Case {
                title: "into the slot that is chosen",
                reader: with_inkswitch,
                prepare: |b| {
                    image(b);
                    vec!["@/three.bin", "--backup", "@/new.bin", "--name", "Three", "--slot", "1"]
                },
            },
        ],
    );
}

#[test]
fn updates() {
    record(
        "update",
        &[Case {
            title: "the loader and the menu app",
            reader: with_inkswitch,
            prepare: |b| {
                build(b, &newer());
                vec!["--build", "@/build", "--backup", "@/new.bin"]
            },
        }],
    );
}

#[test]
fn restores() {
    record(
        "restore",
        &[Case {
            title: "over inkswitch",
            reader: Reader::as_sold,
            prepare: |b| {
                backup(b);
                fs::write(b.folder.join("flash"), Reader::installed().flash).unwrap();
                vec!["@/reader.bin"]
            },
        }],
    );
}

/// Runs each case whole, and then cut in the middle of each of its writes and started again. A cut run does what the whole one
/// does up to its cut, so the record has only the run after it, and how that one ended.
fn record(command: &str, cases: &[Case]) {
    let mut found = String::new();
    for case in cases {
        let whole = run(command, case, None);
        assert!(whole.ends_with("-> Success\n"), "{whole}");
        let (whole_calls, writes) = (&whole, whole.matches(" write-flash ").count());
        write!(found, "== {}\n{whole}", case.title).unwrap();
        let cut: Vec<String> = thread::scope(|scope| {
            let runs: Vec<_> =
                (1..=writes).map(|n| scope.spawn(move || run(command, case, Some((n, whole_calls))))).collect();
            runs.into_iter().map(|r| r.join().unwrap()).collect()
        });
        for (n, calls) in (1..).zip(cut) {
            write!(found, "\n== {}, again after a cut in write {n}\n{calls}", case.title).unwrap();
        }
        found.push('\n');
    }
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/calls/{command}.txt"));
    if env::var_os("RECORD").is_some() {
        fs::write(&file, &found).unwrap();
    }
    let known = fs::read_to_string(&file).unwrap_or_default();
    let other = known
        .lines()
        .zip(found.lines())
        .position(|(a, b)| a != b)
        .unwrap_or(known.lines().count().min(found.lines().count()));
    let at = |text: &str| text.lines().nth(other).unwrap_or("nothing more").to_owned();
    assert!(
        known == found,
        "{command}.txt, line {}:\n  the record has {}\n  esptool got    {}",
        other + 1,
        at(&known),
        at(&found)
    );
}

/// The calls of one run, or of the one after a cut in this write, where the calls of the whole run are given too.
fn run(command: &str, case: &Case, cut: Option<(usize, &str)>) -> String {
    let mut bench = Bench::new(&(case.reader)());
    let args: Vec<String> =
        (case.prepare)(&bench).iter().map(|a| a.replace('@', bench.folder.to_str().unwrap())).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    "yes\n".clone_into(&mut bench.typed);
    if let Some((number, whole)) = cut {
        bench = bench.say("cut", &format!("{number} middle"));
        let calls = start(&bench, command, &args);
        let done = calls.strip_suffix("-> Failure\n").unwrap_or_else(|| panic!("no cut in {calls}"));
        assert!(whole.starts_with(done) && done.matches(" write-flash ").count() == number, "{done}");
        bench = bench.say("cut", "0 ");
    }
    start(&bench, command, &args)
}

fn start(bench: &Bench, command: &str, args: &[&str]) -> String {
    for old in ["log", "given"] {
        let _ = fs::remove_file(bench.folder.join(old));
    }
    let (end, _, log) = bench.run(command, &[port("/dev/reader")], args);
    let given = fs::read_to_string(bench.folder.join("given")).unwrap_or_default();
    let given: HashMap<usize, &str> =
        given.lines().map(|l| l.split_once(' ').unwrap()).map(|(line, what)| (line.parse().unwrap(), what)).collect();
    let mut calls = String::new();
    for (number, line) in (1..).zip(log) {
        calls.push_str(&named(&line, bench));
        if let Some(what) = given.get(&number) {
            write!(calls, "  # {what}").unwrap();
        }
        calls.push('\n');
    }
    writeln!(calls, "-> {end:?}").unwrap();
    calls
}

/// The call with `@` for the folder of the bench, and `@temp` for one that the command made for itself.
fn named(line: &str, bench: &Bench) -> String {
    // A path is written as it is, or as the system knows it.
    let line = [bench.folder.canonicalize().unwrap(), bench.folder.clone()]
        .iter()
        .fold(line.to_owned(), |line, folder| line.replace(folder.to_str().unwrap(), "@"));
    let own = env::temp_dir().join("inkswitch-");
    match line.split_once(own.to_str().unwrap()).and_then(|(call, path)| Some((call, path.split_once('/')?.1))) {
        Some((call, file)) => format!("{call}@temp/{file}"),
        None => line,
    }
}
