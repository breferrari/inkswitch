//! The command line, against a stand-in for esptool that only knows the listed commands.
#![cfg(unix)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "../../core/tests/support/mod.rs"]
mod support;

use std::collections::BTreeSet;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::{env, fs, process};

use inkswitch::{arguments, profiles, run, End, Port, Run, COMMANDS};
use inkswitch_core::{check, Answers, Operation, Step, UsbId};
use support::{repository, Reader, FUSES};

const STAND_IN: &str = r##"#!/usr/bin/env python3
import os, sys
here = os.path.dirname(os.path.abspath(__file__))
args = sys.argv[1:]
def file(name, mode="r"): return open(os.path.join(here, name), mode)
with file("log", "a") as log: log.write(" ".join(args) + "\n")
said = dict(line.rstrip("\n").split("=", 1) for line in file("said"))
print("esptool v" + said["version"])
if args == ["version"]: sys.exit()
assert args[:3] == ["--chip", "auto", "--port"] and args[4:7] == ["--before", "default-reset", "--after"], args
after, command, rest = args[7], args[8], args[9:]
calls = sum(1 for line in file("log") if command in line)
fail = said.get("fail", "").split()
if command in fail or (command + ":once" in fail and calls == 1) or ("restart" in fail and after == "hard-reset"):
    print("MAC:                1a:2b:3c:4d:5e:6f")
    print("A fatal error occurred: Failed to connect, MAC 1a:2b:3c:4d:5e:6f", file=sys.stderr)
    print("A fatal error occurred: No serial data received.", file=sys.stderr)
    sys.exit(2)
print("Chip type:          ESP32-S3 (QFN56) (revision v0.2)\nMAC:                1a:2b:3c:4d:5e:6f\n")
if command == "get-security-info":
    print("Flags: %s (0b0)\nKey Purposes: (0, 0, 0, 0, 0, 0, 12)\nChip ID: 9\nAPI Version: 0" % said["flags"])
    print("SPI Boot Crypt Count (SPI_BOOT_CRYPT_CNT): 0x0")
elif command == "flash-id": print("Manufacturer: 20\nDevice: 4018\nDetected flash size: 16MB")
elif command == "read-mem": print("%s = %s" % (rest[0], said[rest[0]]))
elif command == "read-flash":
    at, size, out = int(rest[0], 0), int(rest[1], 0), rest[2]
    with file("flash", "rb") as flash:
        flash.seek(at)
        data = flash.read(size)
    with open(out, "wb") as f: f.write(data[:-1] if "short" in fail else data)
else: sys.exit("the stand-in does not know " + command)
"##;

struct Bench {
    folder: PathBuf,
    said: Vec<(String, String)>,
}

impl Drop for Bench {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}

impl Bench {
    fn new(reader: &Reader) -> Self {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let name = format!("inkswitch-test-{}-{}", process::id(), COUNT.fetch_add(1, Ordering::Relaxed));
        let folder = env::temp_dir().join(name);
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("esptool"), STAND_IN).unwrap();
        fs::set_permissions(folder.join("esptool"), fs::Permissions::from_mode(0o755)).unwrap();
        fs::write(folder.join("flash"), &reader.flash).unwrap();
        let mut said = vec![("version".to_owned(), "5.7.0".to_owned())];
        said.push(("flags".to_owned(), format!("{:#010x}", reader.security.unwrap().flags)));
        for (address, value) in FUSES.iter().zip(reader.fuses) {
            said.push((format!("{address:#010x}"), format!("{:#010x}", value.unwrap())));
        }
        Self { folder, said }
    }

    fn say(mut self, key: &str, value: &str) -> Self {
        self.said.push((key.to_owned(), value.to_owned()));
        self
    }

    fn check(&self, ports: &[Port], more: &[&str]) -> (End, String, Vec<String>) {
        let said: String = self.said.iter().map(|(k, v)| format!("{k}={v}\n")).collect();
        fs::write(self.folder.join("said"), said).unwrap();
        let esptool = self.folder.join("esptool");
        let mut args = vec!["check", "--esptool", esptool.to_str().unwrap()];
        args.extend(more);
        let args: Vec<String> = args.into_iter().map(str::to_owned).collect();
        let mut out = Vec::new();
        let end = run(&args, ports, &mut out).unwrap();
        let log = fs::read_to_string(self.folder.join("log")).unwrap_or_default();
        let out = String::from_utf8(out).unwrap();
        assert!(!out.contains("1a:2b"), "the MAC address is shown:\n{out}");
        (end, out, log.lines().map(str::to_owned).collect())
    }
}

fn port(name: &str) -> Port {
    Port { name: name.to_owned(), usb: profiles().unwrap()[0].usb }
}

fn has(out: &str, lines: &[&str]) {
    for line in lines {
        assert!(out.contains(line), "no \"{line}\" in:\n{out}");
    }
}

#[test]
fn a_reader_as_it_is_sold() {
    let (end, out, log) = Bench::new(&Reader::as_sold()).check(&[port("/dev/reader")], &[]);
    assert_eq!(end, End::Success, "{out}");
    has(&out, &[&profiles().unwrap()[0].model, "app0:       calls itself YACP 2.1.0", "inkswitch:  not installed"]);
    has(&out, &["Nothing is written", "It restarts at the end", "Loader:     not known"]);
    let (last, before) = log.split_last().unwrap();
    assert_eq!(before[0], "version");
    assert!(before[1..].iter().all(|l| l.contains("--after no-reset ")), "{log:#?}");
    assert_eq!(last, "--chip auto --port /dev/reader --before default-reset --after hard-reset flash-id");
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
    assert!(log[5].contains("--after hard-reset"));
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
        assert!(log.last().unwrap().contains("--after hard-reset"));
    }
    let (end, out, _) = Bench::new(&Reader::as_sold()).say("fail", "read-mem").check(&ports, &[]);
    assert_eq!(end, End::Refusal);
    has(&out, &["a lock cannot be ruled out"]);
    let (end, out, _) = Bench::new(&Reader::as_sold()).say("flags", "nothing").check(&ports, &[]);
    assert_eq!(end, End::Refusal);
    has(&out, &["security information cannot be read"]);
    let (end, out, _) = Bench::new(&Reader::as_sold()).say("fail", "restart").check(&ports, &[]);
    assert_eq!(end, End::Failure);
    has(&out, &["could not be restarted", "Press its reset button"]);
}

#[test]
fn an_esptool_that_will_not_do() {
    let ports = [port("/dev/reader")];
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
        vec!["install"],
        vec!["check", "--port"],
        vec!["check", "--force", "x"],
        vec!["check", "--backup", "x"],
    ] {
        let args: Vec<String> = args.into_iter().map(str::to_owned).collect();
        assert_eq!(run(&args, &[port("/dev/reader")], &mut out).unwrap(), End::Failure);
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
        let args = arguments(&port, run).into_iter().map(|a| a.into_string().unwrap());
        args.collect::<Vec<_>>().join(" ")
    };
    let base = "--chip auto --port /dev/reader --before default-reset --after";
    assert_eq!(line(Run::Version), "version");
    assert_eq!(line(Run::Restart), format!("{base} hard-reset flash-id"));
    let (_, asked) = Reader::installed().check();
    let mut commands = BTreeSet::from(["version".to_owned()]);
    for operation in asked {
        let want = match operation {
            Operation::SecurityInfo => "get-security-info".to_owned(),
            Operation::FlashId => "flash-id".to_owned(),
            Operation::ReadFuse(r) => format!("read-mem {:#010x}", r.address()),
            Operation::ReadFlash(r) => format!("read-flash {:#x} {:#x} /tmp/piece", r.offset(), r.length()),
        };
        assert_eq!(line(Run::Ask(operation, Path::new("/tmp/piece"))), format!("{base} no-reset {want}"));
        commands.insert(want.split(' ').next().unwrap().to_owned());
    }
    assert_eq!(commands, COMMANDS.iter().map(|c| (*c).to_owned()).collect());
}

/// What this program may ever start. `write-flash` and `verify-flash` come with the commands that write, and then in
/// fixed shapes: flash mode, frequency and size as `keep`, and never `--force`, `--encrypt` or `--erase-all`.
const MAY_EVER: [&str; 7] =
    ["version", "get-security-info", "flash-id", "read-mem", "read-flash", "write-flash", "verify-flash"];

/// Never: they burn a fuse, run code or write a register that can burn one, lock a flash chip for good, or erase
/// what no backup was compared with.
const NEVER: [&str; 13] = [
    "espefuse",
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
        assert!(MAY_EVER.contains(&command), "{command} is not one that may be started");
    }
    let mut starts = 0;
    for folder in ["core/src", "cli/src"] {
        for file in fs::read_dir(repository().join("installer").join(folder)).unwrap() {
            let path = file.unwrap().path();
            let text = fs::read_to_string(&path).unwrap();
            for word in NEVER.iter().filter(|w| **w != "espefuse") {
                for word in [(*word).to_owned(), word.replace('-', "_")] {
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
fn each_profile_names_its_table() {
    for file in fs::read_dir(repository().join("profiles")).unwrap() {
        let path = file.unwrap().path();
        if path.extension().unwrap() == "toml" {
            let table = path.with_extension("partitions.csv");
            let line = format!("file = \"{}\"", table.file_name().unwrap().to_string_lossy());
            assert!(fs::read_to_string(&path).unwrap().contains(&line), "{} has no {line}", path.display());
        }
    }
    assert!(matches!(check(&profiles().unwrap(), &Answers::default()), Step::Ask(Operation::SecurityInfo)));
}
