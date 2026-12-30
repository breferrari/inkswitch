//! The command line, against a stand-in for esptool that only knows the listed commands.
#![cfg(unix)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod bench;
#[path = "../../core/tests/support/mod.rs"]
mod support;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::{env, fs, process};

use bench::{has, port, Bench};
use inkswitch::{arguments, profiles, run, End, Port, Run, COMMANDS};
use inkswitch_core::{check, Answers, Operation, Step, UsbId};
use support::{repository, Reader};

#[test]
fn a_reader_as_it_is_sold() {
    let (end, out, log) = Bench::new(&Reader::as_sold()).check(&[port("/dev/reader")], &[]);
    assert_eq!(end, End::Success, "{out}");
    has(&out, &[&profiles().unwrap()[0].model, "app0:       calls itself YACP 2.1.0", "inkswitch:  not installed"]);
    has(&out, &["Nothing is written", "It restarts at the end", "Loader:     not known"]);
    let (last, before) = log.split_last().unwrap();
    assert_eq!(before[0], "version");
    assert!(before[1..].iter().all(|l| l.contains("--after no-reset-stub ")), "{log:#?}");
    assert_eq!(last, "--chip auto --port /dev/reader --before no-reset --after watchdog-reset flash-id");
    assert_eq!(log.iter().filter(|l| l.contains("default-reset")).count(), 1, "one reset, at the first question");
}

#[test]
fn a_reader_with_inkswitch() {
    let (end, out, _) = Bench::new(&Reader::installed()).check(&[port("/dev/reader")], &[]);
    assert_eq!(end, End::Success, "{out}");
    has(&out, &["Loader:     inkswitch's", "app1:       empty", "inkswitch:  installed"]);
}

#[test]
fn a_locked_reader_is_refused() {
    let mut reader = Reader::as_sold();
    reader.security.as_mut().unwrap().flags = 1;
    reader.fuses[3] = Some(0x10);
    let (end, out, _) = Bench::new(&reader).check(&[port("/dev/reader")], &[]);
    assert_eq!(end, End::Refusal);
    has(&out, &["writes nothing", "secure boot is on", "download mode over USB is off"]);
}

#[test]
fn no_reader_and_more_than_one() {
    let bench = Bench::new(&Reader::as_sold());
    let other = Port { name: "/dev/other".to_owned(), usb: UsbId { vendor: 1, product: 2 } };
    let (end, out, log) = bench.check(std::slice::from_ref(&other), &[]);
    assert_eq!((end, log.len()), (End::Refusal, 0));
    has(&out, &["No reader was found", "locked before they were sold", &profiles().unwrap()[0].download_mode]);

    let two = [port("/dev/a"), port("/dev/b"), other];
    let (end, out, log) = bench.check(&two, &[]);
    assert_eq!((end, log.len()), (End::Refusal, 0));
    has(&out, &["More than one", "/dev/a", "/dev/b"]);
    for name in ["/dev/other", "/etc/passwd", "--trace"] {
        let (end, _, log) = bench.check(&two, &["--port", name]);
        assert_eq!((end, log.len()), (End::Refusal, 0), "{name}");
    }
    let (end, _, log) = bench.check(&two, &["--port", "/dev/b"]);
    assert_eq!(end, End::Success);
    assert!(log[1..].iter().all(|l| l.contains("--port /dev/b ")));
}

#[test]
fn a_reader_that_does_not_answer_is_still_restarted() {
    let bench = Bench::new(&Reader::as_sold()).say("fail", "get-security-info flash-id");
    let (end, out, log) = bench.check(&[port("/dev/reader")], &[]);
    assert_eq!(end, End::Refusal);
    has(
        &out,
        &["does not answer in download mode", "No serial data received", "download mode by hand", "reset button"],
    );
    assert_eq!(log.len(), 6, "each asked twice, then the restart: {log:#?}");
    assert!(log[5].contains("--after watchdog-reset"));
}

#[test]
fn a_question_that_fails() {
    let ports = [port("/dev/reader")];
    let (end, _, log) = Bench::new(&Reader::as_sold()).say("fail", "read-flash:once").check(&ports, &[]);
    assert_eq!(end, End::Success);
    assert_eq!(log.iter().filter(|l| l.contains("read-flash 0x0 0x9000")).count(), 2);

    for fail in ["read-flash", "short"] {
        let (end, out, log) = Bench::new(&Reader::as_sold()).say("fail", fail).check(&ports, &[]);
        assert_eq!(end, End::Refusal);
        has(&out, &["a part of the flash cannot be read"]);
        assert!(log.last().unwrap().contains("--after watchdog-reset"));
    }
    let (end, out, _) = Bench::new(&Reader::as_sold()).say("fail", "read-mem").check(&ports, &[]);
    assert_eq!(end, End::Refusal);
    has(&out, &["a lock cannot be ruled out"]);
    let (end, out, _) = Bench::new(&Reader::as_sold()).say("flags", "nothing").check(&ports, &[]);
    assert_eq!(end, End::Refusal);
    has(&out, &["security information cannot be read"]);
    let (end, out, _) = Bench::new(&Reader::as_sold()).say("fail", "restart").check(&ports, &[]);
    assert_eq!(end, End::Failure);
    has(&out, &["could not be restarted", "take the cable off and press Power"]);
}

#[test]
fn an_esptool_that_will_not_do() {
    let ports = [port("/dev/reader")];
    let old = Bench::new(&Reader::as_sold());
    let script = fs::read_to_string(old.folder.join("esptool")).unwrap();
    fs::write(old.folder.join("esptool"), script.replace("\"esptool v\"", "\"esptool.py v\"")).unwrap();
    let (end, out, _) = old.say("version", "4.4").check(&ports, &[]);
    assert_eq!(end, End::Refusal);
    has(&out, &["this is esptool 4.4", "5.7 or later"]);
    for version in ["5.6.9", "4.12.0", "later"] {
        let (end, out, log) = Bench::new(&Reader::as_sold()).say("version", version).check(&ports, &[]);
        assert_eq!((end, log.len()), (End::Refusal, 1), "{out}");
        has(&out, &[version, "5.7 or later"]);
    }
    for version in ["5.10.0", "6.0"] {
        assert_eq!(Bench::new(&Reader::as_sold()).say("version", version).check(&ports, &[]).0, End::Success);
    }
    let bench = Bench::new(&Reader::as_sold());
    for file in ["/nowhere/esptool", "/bin/sh", "/usr/bin/espefuse", ""] {
        let (end, out, log) = bench.check(&ports, &["--esptool", file]);
        assert_eq!((end, log.len()), (End::Refusal, 0));
        has(&out, &["cannot be started"]);
    }
}

#[test]
fn what_is_not_a_command() {
    let mut out = Vec::new();
    for args in [
        vec![],
        vec!["update"],
        vec!["check", "--port"],
        vec!["check", "--force", "x"],
        vec!["check", "--backup", "x", "--port", "y"],
        vec!["check", "x"],
        vec!["backup"],
        vec!["backup", "x", "y"],
        vec!["backup", "--trace"],
        vec!["backup", "x", "--port", "a", "--port", "b"],
    ] {
        let args: Vec<String> = args.into_iter().map(str::to_owned).collect();
        assert_eq!(run(&args, &[port("/dev/reader")], &mut std::io::empty(), &mut out).unwrap(), End::Failure);
    }
}

#[test]
fn nothing_of_the_flash_is_left_behind() {
    let folders = || -> BTreeSet<PathBuf> {
        let mine = format!("inkswitch-{}-", process::id());
        let all = fs::read_dir(env::temp_dir()).unwrap().map(|e| e.unwrap().path());
        all.filter(|p| p.file_name().unwrap().to_string_lossy().starts_with(&mine)).collect()
    };
    let bench = Bench::new(&Reader::as_sold());
    bench.check(&[port("/dev/reader")], &[]);
    let log = fs::read_to_string(bench.folder.join("log")).unwrap();
    let read = log.lines().find(|l| l.contains("read-flash")).unwrap();
    let file = Path::new(read.rsplit(' ').next().unwrap());
    assert!(!folders().contains(file.parent().unwrap()), "{} is still there", file.display());
}

/// Every question that the core has, with the whole argument list that it becomes.
#[test]
fn the_whole_argument_lists() {
    let port = port("/dev/reader");
    let line = |run: Run| {
        let args = arguments(&port, true, run).into_iter().map(|a| a.into_string().unwrap());
        args.collect::<Vec<_>>().join(" ")
    };
    let base = "--chip auto --port /dev/reader --before default-reset --after";
    assert_eq!(line(Run::Version), "version");
    assert_eq!(line(Run::Restart), format!("{base} watchdog-reset flash-id"));
    let later = arguments(&port, false, Run::Restart).into_iter().map(|a| a.into_string().unwrap());
    let later = later.collect::<Vec<_>>().join(" ");
    assert_eq!(later, "--chip auto --port /dev/reader --before no-reset --after watchdog-reset flash-id");
    let (_, asked) = Reader::installed().check();
    let mut commands = BTreeSet::from(["version".to_owned()]);
    for operation in asked {
        let want = match operation {
            Operation::SecurityInfo => "get-security-info".to_owned(),
            Operation::FlashId => "flash-id".to_owned(),
            Operation::ReadFuse(r) => format!("read-mem {:#010x}", r.address()),
            Operation::ReadFlash(r) => format!("read-flash {:#x} {:#x} /tmp/piece", r.offset(), r.length()),
        };
        assert_eq!(line(Run::Ask(operation, Path::new("/tmp/piece"))), format!("{base} no-reset-stub {want}"));
        commands.insert(want.split(' ').next().unwrap().to_owned());
    }
    // --no-stub is never there: without the stub, the chip's ROM may erase more than was asked.
    let keep = "--flash-mode keep --flash-freq keep --flash-size keep";
    let piece = Path::new("/tmp/piece");
    assert_eq!(line(Run::Compare(0, piece)), format!("{base} no-reset-stub verify-flash {keep} 0x0 /tmp/piece"));
    commands.insert("verify-flash".to_owned());
    assert_eq!(line(Run::Write(0x8000, piece)), format!("{base} no-reset-stub write-flash {keep} 0x8000 /tmp/piece"));
    commands.insert("write-flash".to_owned());
    assert_eq!(commands, COMMANDS.iter().map(|c| (*c).to_owned()).collect());
}

/// What this program may ever start. `write-flash` and `verify-flash` have fixed shapes: flash mode, frequency and size as `keep`, and never `--force`, `--encrypt` or `--erase-all`.
const MAY_EVER: [&str; 7] =
    ["version", "get-security-info", "flash-id", "read-mem", "read-flash", "write-flash", "verify-flash"];

/// Never: they burn a fuse, run code or write a register that can burn one, lock a flash chip for good, or erase
/// what no backup was compared with.
const NEVER: [&str; 12] = [
    "espsecure",
    "burn",
    "write-mem",
    "load-ram",
    "write-flash-status",
    "erase-flash",
    "erase-region",
    "--force",
    "--encrypt",
    "--erase-all",
    "/bin/sh",
    "sh -c",
];

#[test]
fn no_command_can_write_a_fuse() {
    for command in COMMANDS {
        assert!(MAY_EVER.contains(command), "{command} is not one that may be started");
    }
    let mut starts = 0;
    let mut folders = ["core/src", "cli/src"].map(|f| repository().join("installer").join(f)).to_vec();
    while let Some(folder) = folders.pop() {
        for file in fs::read_dir(folder).unwrap() {
            let path = file.unwrap().path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let text = fs::read_to_string(&path).unwrap();
            for word in NEVER {
                for word in [word.to_owned(), word.replace('-', "_")] {
                    assert!(!text.contains(&word), "{} has {word}", path.display());
                }
            }
            // chip.rs names the file that the fuse layout is from.
            assert!(!text.contains("\"espefuse") && !text.contains("\"run\""), "{}", path.display());
            let here = text.matches("Command::new").count();
            assert!(here == 0 || path.ends_with("cli/src/esptool.rs"), "{} starts a program", path.display());
            starts += here;
        }
    }
    assert_eq!(starts, 1);
}

#[test]
fn the_profiles_in_the_program_are_read() {
    assert!(matches!(check(&profiles().unwrap(), &Answers::default()), Step::Ask(Operation::SecurityInfo)));
}

/// The normal build has the writes that worked on a reader, and does not know the others.
#[cfg(not(feature = "untried"))]
#[test]
fn only_what_was_tried_on_a_reader_is_offered() {
    let bench = Bench::new(&Reader::installed());
    let ports = [port("/dev/reader")];
    for (command, args) in [
        ("remove", vec!["--keep", "1", "--backup", "b", "--originals", "o"]),
        ("restore", vec!["b", "--other-reader", "--backup", "c"]),
    ] {
        let (end, out, log) = bench.run(command, &ports, &args);
        assert_eq!((end, log.len()), (End::Refusal, 0), "{command}: {out}");
        has(&out, &[&format!("`inkswitch {command}"), "is not in this build yet", "Nothing was written"]);
        assert_eq!(out.contains("--other-reader"), command == "restore", "{out}");
    }
    let (_, usage, _) = bench.run("help", &ports, &[]);
    has(
        &usage,
        &["usage: ", "inkswitch install", "inkswitch add", "inkswitch update --build", "inkswitch restore <file>"],
    );
    // Nobody was told of this one, so it is like a word that is not known.
    let both = ["--backup", "b", "--build", "c", "--first", "keep", "--second", "keep"];
    let (end, out, log) = bench.run("setup", &ports, &both);
    assert_eq!((end, log.len(), &out), (End::Failure, 0, &usage));
    for other in ["inkswitch remove", "--other-reader", "inkswitch setup", "--first"] {
        assert!(!usage.contains(other), "{other}: {usage}");
    }
}
