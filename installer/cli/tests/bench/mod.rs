//! A stand-in for esptool that only knows the listed commands, with a made reader behind it.
#![allow(dead_code, clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::{env, fs, process};

use inkswitch::{profiles, run, End, Port};

use crate::support::{Reader, FUSES};

const STAND_IN: &str = r##"#!/usr/bin/env python3
import hashlib, os, sys
here = os.path.dirname(os.path.abspath(__file__))
args = sys.argv[1:]
KEEP = ["--flash-mode", "keep", "--flash-freq", "keep", "--flash-size", "keep"]
def file(name, mode="r"): return open(os.path.join(here, name), mode)
with file("log", "a") as log: log.write(" ".join(args) + "\n")
said = dict(line.rstrip("\n").split("=", 1) for line in file("said"))
print("esptool v" + said["version"])
if args == ["version"]: sys.exit()
assert args[:3] == ["--chip", "auto", "--port"] and args[4] == "--before" and args[6] == "--after", args
after, command, rest = args[7], args[8], args[9:]
# With "swap", another reader is on the cable from that start of esptool on.
starts = sum(1 for line in file("log") if "--chip" in line)
mac = "1a:2b:3c:4d:5e:" + ("70" if starts >= int(said.get("swap", 1 << 30)) else "6f")
# Only the first start may reset the reader, and one after a start that failed.
mark = os.path.join(here, "in-download-mode")
known = os.path.exists(mark)
assert args[5] == ("no-reset" if known else "default-reset"), args
calls = sum(1 for line in file("log") if command in line)
fail = said.get("fail", "").split()
if command in fail or (command + ":once" in fail and calls == 1) or ("restart" in fail and after == "watchdog-reset"):
    if known: os.remove(mark)
    print("MAC:                " + mac)
    print("A fatal error occurred: Failed to connect, MAC " + mac, file=sys.stderr)
    print("A fatal error occurred: No serial data received.", file=sys.stderr)
    sys.exit(2)
print("Chip type:          ESP32-S3 (QFN56) (revision " + said.get("revision", "v0.2") + ")\nMAC:                " + mac + "\n")
if after == "no-reset-stub": file("in-download-mode", "w").close()
elif known: os.remove(mark)
# nvs holds the owner's networks, and littlefs and coredump may hold anything. Only a backup covers them, and a piece never.
# A piece of firmware lies beside the backup. The temporary folder gets the loader, the table, the record and the few bytes that say what is in the slots.
def private(at, size, path):
    folder, top = os.path.realpath(os.path.dirname(path)), os.path.realpath(here)
    if (at < 0xE000 and at + size > 0x9000) or at + size > 0xFD0000: assert folder.startswith(top) and not folder.endswith(".pieces"), "the owner's data in " + path
    beside = folder.startswith(top)
    assert beside or (command == "read-flash" and (size <= 0x2000 or at + size <= 0x9000)), "a piece of firmware in " + path
    if not beside or folder.endswith(".pieces"): assert os.stat(folder).st_mode & 0o77 == 0, "others can look into " + folder
# What a write or a comparison got, for the record of the calls: the line of the log, the bytes and the beginning of their hash.
if command in ("write-flash", "verify-flash"):
    data = file(rest[-1], "rb").read()
    with file("given", "a") as given: given.write("%d %d %s\n" % (sum(1 for line in file("log")), len(data), hashlib.sha256(data).hexdigest()[:12]))
# With "changes", a file changes when a command starts for the nth time.
number, when, path = said.get("changes", "0 - -").split(" ", 2)
if command == when and calls == int(number):
    with open(path, "r+b") as f:
        f.seek(0x20000)
        f.write(b"changed")
if command == "get-security-info":
    print("Flags: %s (0b0)\nKey Purposes: (0, 0, 0, 0, 0, 0, 12)\nChip ID: 9\nAPI Version: 0" % said["flags"])
    print("SPI Boot Crypt Count (SPI_BOOT_CRYPT_CNT): 0x0")
elif command == "flash-id": print("Manufacturer: 20\nDevice: 4018\nDetected flash size: 16MB")
elif command == "read-mem": print("%s = %s" % (rest[0], said[rest[0]]))
elif command == "read-flash":
    at, size, out = int(rest[0], 0), int(rest[1], 0), rest[2]
    private(at, size, out)
    with file("flash", "rb") as flash:
        flash.seek(at)
        data = flash.read(size)
    with open(out, "wb") as f: f.write(data[:-1] if "short" in fail else data)
    # With "rights", the file has those, as on a disk that does not keep the ones it was made with.
    if "rights" in said: os.chmod(out, int(said["rights"], 8))
elif command == "verify-flash":
    if "silent" in fail: sys.exit()
    assert rest[:6] == KEEP and len(rest) == 8, rest
    at = int(rest[6], 0)
    private(at, os.path.getsize(rest[7]), rest[7])
    if "appears" in said: open(said["appears"], "x").write("somebody else's")
    with file("flash", "rb") as flash, open(rest[7], "rb") as mine:
        flash.seek(at)
        want = mine.read()
        same = flash.read(len(want)) == want
    print("Verification successful (digest matched)." if same and "differs" not in fail else "Verification failed (digest mismatch).")
    if not same or "differs" in fail: sys.exit(2)
elif command == "write-flash":
    assert rest[:6] == KEEP and len(rest) == 8 and after == "no-reset-stub", rest
    at, data = int(rest[6], 0), file(rest[7], "rb").read()
    private(at, len(data), rest[7])
    assert at % 4096 == 0 and len(data) % 4096 == 0, "not whole sectors"
    number, how = (said.get("cut", "0 ") + " ").split(" ")[:2]
    cut = how if calls == int(number) else ""
    if cut == "middle": data = b"\xff" * 4096 + data[4096:len(data) // 8192 * 4096]
    with file("flash", "r+b") as flash:
        flash.seek(at)
        if cut != "before": flash.write(b"\0" + data[1:] if cut == "wrong" else data)
        # With "rot", a byte somewhere else changes during that write.
        number, place = (said.get("rot", "0 0")).split(" ")
        if calls == int(number):
            flash.seek(int(place, 0))
            flash.write(b"\x5a")
    if cut and cut != "wrong": sys.exit("A fatal error occurred: the cable is out")
    print("Hash of data verified.")
else: sys.exit("the stand-in does not know " + command)
"##;

/// Writes a program that a test starts. Another process does the writing: a file that this one has open for writing goes along to
/// each child that another test starts in that moment, and Linux starts no program that somebody still has open like that.
pub fn program(path: &Path, text: &str) {
    let mut shell = Command::new("/bin/sh");
    let mut shell =
        shell.args(["-c", r#"cat > "$0" && chmod 755 "$0""#]).arg(path).stdin(Stdio::piped()).spawn().unwrap();
    shell.stdin.take().unwrap().write_all(text.as_bytes()).unwrap();
    assert!(shell.wait().unwrap().success());
}

pub struct Bench {
    pub folder: PathBuf,
    said: Vec<(String, String)>,
    /// What the owner types.
    pub typed: String,
}

impl Drop for Bench {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}

impl Bench {
    pub fn new(reader: &Reader) -> Self {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let name = format!("inkswitch-test-{}-{}", process::id(), COUNT.fetch_add(1, Ordering::Relaxed));
        let folder = env::temp_dir().join(name);
        fs::create_dir(&folder).unwrap();
        program(&folder.join("esptool"), STAND_IN);
        fs::write(folder.join("flash"), &reader.flash).unwrap();
        let mut said = vec![("version".to_owned(), "5.7.0".to_owned())];
        said.push(("flags".to_owned(), format!("{:#010x}", reader.security.unwrap().flags)));
        for (address, value) in FUSES.iter().zip(reader.fuses) {
            said.push((format!("{address:#010x}"), format!("{:#010x}", value.unwrap())));
        }
        Self { folder, said, typed: String::new() }
    }

    pub fn say(mut self, key: &str, value: &str) -> Self {
        self.said.push((key.to_owned(), value.to_owned()));
        self
    }

    pub fn check(&self, ports: &[Port], more: &[&str]) -> (End, String, Vec<String>) {
        self.run("check", ports, more)
    }

    pub fn run(&self, command: &str, ports: &[Port], more: &[&str]) -> (End, String, Vec<String>) {
        let said: String = self.said.iter().map(|(k, v)| format!("{k}={v}\n")).collect();
        fs::write(self.folder.join("said"), said).unwrap();
        // Each run of the program has a first start of its own.
        let _ = fs::remove_file(self.folder.join("in-download-mode"));
        let esptool = self.folder.join("esptool");
        let mut args = vec![command];
        args.extend(more);
        if command != "check" || !more.contains(&"--backup") {
            args.extend(["--esptool", esptool.to_str().unwrap()].iter().filter(|_| !more.contains(&"--esptool")));
        }
        let args: Vec<String> = args.into_iter().map(str::to_owned).collect();
        let mut out = Vec::new();
        let end = run(&args, ports, &mut self.typed.as_bytes(), &mut out).unwrap();
        let log = fs::read_to_string(self.folder.join("log")).unwrap_or_default();
        let out = String::from_utf8(out).unwrap();
        assert!(!out.to_lowercase().contains("1a:2b"), "the MAC address is shown:\n{out}");
        // After a write that stopped, a reset could leave a reader that does not start.
        let stopped = out.contains("Leave it on the cable, and run this");
        let by_hand = ["reset button", "take the cable off"].iter().any(|w| out.contains(w));
        assert!(!(stopped && by_hand), "it says to reset, and not to:\n{out}");
        (end, out, log.lines().map(str::to_owned).collect())
    }
}

/// The start of esptool with which a command looks last at which reader it is, before its first write.
pub fn last_look(log: &[String]) -> usize {
    let starts: Vec<&String> = log.iter().filter(|l| l.contains("--chip")).collect();
    let write = starts.iter().position(|l| l.contains("write-flash")).expect("nothing was written");
    1 + starts[..write].iter().rposition(|l| l.contains("flash-id")).expect("it did not look")
}

pub fn port(name: &str) -> Port {
    Port { name: name.to_owned(), usb: profiles().unwrap()[0].usb }
}

pub fn has(out: &str, lines: &[&str]) {
    for line in lines {
        assert!(out.contains(line), "no \"{line}\" in:\n{out}");
    }
}
