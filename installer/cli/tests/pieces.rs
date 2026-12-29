//! Where the pieces of firmware lie that esptool gets, and what is left of them. No test here can reach a reader.
#![cfg(all(unix, feature = "install"))]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod bench;
#[path = "../../core/tests/support/mod.rs"]
mod support;

use std::fs::{self, File, Permissions};
use std::os::unix::fs::{symlink, DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};

use bench::{has, port, Bench};
use inkswitch::End;
use support::made::{firmware, installed};
use support::Reader;

/// A reader with inkswitch, and a firmware to add to it.
struct Try {
    bench: Bench,
    file: PathBuf,
    pieces: PathBuf,
}

impl Try {
    fn new() -> Self {
        let mut reader = Reader::as_sold();
        reader.flash = installed([true, true], 0).1;
        let mut bench = Bench::new(&reader);
        fs::write(bench.folder.join("three.bin"), firmware("three", 0x2_0000)).unwrap();
        "yes\n".clone_into(&mut bench.typed);
        let (file, pieces) = (bench.folder.join("new.bin"), bench.folder.join("new.bin.pieces"));
        Self { bench, file, pieces }
    }

    fn say(mut self, key: &str, value: &str) -> Self {
        self.bench = self.bench.say(key, value);
        self
    }

    /// What a killed run leaves, and `more`.
    fn left(&self, more: &[&str]) {
        fs::DirBuilder::new().mode(0o700).create(&self.pieces).unwrap();
        for name in ["10000.piece", "fce000.read", "lock"].iter().chain(more) {
            fs::write(self.pieces.join(name), "left").unwrap();
        }
    }

    fn add_to(&self, backup: &Path) -> (End, String, Vec<String>) {
        let image = self.bench.folder.join("three.bin");
        let args = [image.to_str().unwrap(), "--backup", backup.to_str().unwrap(), "--name", "Three"];
        self.bench.run("add", &[port("/dev/reader")], &args)
    }

    fn add(&self) -> (End, String, Vec<String>) {
        self.add_to(&self.file)
    }

    /// Refused before esptool was started even once.
    fn refused(&self, backup: &Path, why: &str) {
        let (end, out, log) = self.add_to(backup);
        assert_eq!(end, End::Refusal, "{out}");
        has(&out, &[why, "Nothing was written to the reader."]);
        assert!(log.is_empty(), "{log:?}");
        assert!(!self.file.exists());
    }

    fn names(&self) -> Vec<String> {
        let all = fs::read_dir(&self.pieces).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap());
        let mut names: Vec<String> = all.collect();
        names.sort();
        names
    }
}

#[test]
fn pieces_lie_beside_the_backup_and_go() {
    let it = Try::new();
    let (end, out, log) = it.add();
    assert_eq!(end, End::Success, "{out}");
    let write = log.iter().find(|l| l.contains("write-flash")).unwrap();
    assert!(write.contains("/new.bin.pieces/") && write.ends_with(".piece"), "{write}");
    assert!(!it.pieces.exists());
}

#[test]
fn nothing_stays_after_a_no_a_stop_or_a_backup_that_failed() {
    let mut no = Try::new();
    "no\n".clone_into(&mut no.bench.typed);
    for (it, end) in [
        (no, End::Refusal),
        (Try::new().say("cut", "1 middle"), End::Failure),
        (Try::new().say("fail", "verify-flash"), End::Refusal),
        (Try::new().say("version", "4.1"), End::Refusal),
    ] {
        let (ended, out, _) = it.add();
        assert_eq!(ended, end, "{out}");
        assert!(!it.pieces.exists(), "{out}");
    }
}

#[test]
fn the_next_run_removes_what_a_killed_one_left() {
    let it = Try::new();
    it.left(&[]);
    let (end, out, _) = it.add();
    assert_eq!(end, End::Success, "{out}");
    assert!(!it.pieces.exists());
}

#[test]
fn what_is_not_from_here_stays() {
    let it = Try::new();
    // The last three are nearly names of a piece.
    let others = ["notes.txt", "x.piece", "010000.piece", "10000.Piece2"];
    it.left(&others);
    fs::create_dir(it.pieces.join("20000.piece")).unwrap();
    let mine = it.bench.folder.join("mine");
    fs::write(&mine, "mine").unwrap();
    symlink(&mine, it.pieces.join("30000.piece")).unwrap();
    let (end, out, _) = it.add();
    assert_eq!(end, End::Success, "{out}");
    assert_eq!(it.names(), ["010000.piece", "10000.Piece2", "20000.piece", "30000.piece", "notes.txt", "x.piece"]);
    assert_eq!(fs::read(&mine).unwrap(), b"mine");
}

#[test]
fn a_run_that_still_goes_on_is_left_alone() {
    let it = Try::new();
    it.left(&[]);
    let lock = File::open(it.pieces.join("lock")).unwrap();
    lock.lock().unwrap();
    let other_name = it.bench.folder.join("link");
    symlink(&it.bench.folder, &other_name).unwrap();
    for backup in [it.file.clone(), other_name.join("new.bin")] {
        it.refused(&backup, "another run works with this backup");
    }
    assert_eq!(it.names(), ["10000.piece", "fce000.read", "lock"]);
    // A program that another test starts right now has a copy of the open file, and would keep the lock after a drop.
    lock.unlock().unwrap();
    assert_eq!(it.add().0, End::Success);
}

#[test]
fn a_folder_that_others_can_reach_is_refused() {
    let it = Try::new();
    it.left(&[]);
    for mode in [0o755, 0o710, 0o702] {
        fs::set_permissions(&it.pieces, Permissions::from_mode(mode)).unwrap();
        it.refused(&it.file, "others have rights to it");
    }
    assert_eq!(it.names(), ["10000.piece", "fce000.read", "lock"]);
}

#[test]
fn a_link_or_a_file_in_its_place_is_refused() {
    let it = Try::new();
    let private = it.bench.folder.join("private");
    fs::DirBuilder::new().mode(0o700).create(&private).unwrap();
    fs::write(private.join("10000.piece"), "mine").unwrap();
    symlink(&private, &it.pieces).unwrap();
    it.refused(&it.file, "something else has that name");
    assert!(private.join("10000.piece").exists());
    fs::remove_file(&it.pieces).unwrap();
    fs::write(&it.pieces, "mine").unwrap();
    it.refused(&it.file, "something else has that name");
    assert_eq!(fs::read(&it.pieces).unwrap(), b"mine");
}

/// Somebody else could put another folder in the place of ours there.
#[test]
fn a_place_where_everybody_writes_is_refused_but_not_for_a_restore() {
    let it = Try::new();
    let folder = it.bench.folder.join("shared");
    fs::create_dir(&folder).unwrap();
    let file = folder.join("new.bin");
    let rights = |mode| fs::set_permissions(&folder, Permissions::from_mode(mode)).unwrap();

    let ports = [port("/dev/reader")];
    let (end, out, _) = it.bench.run("backup", &ports, &[file.to_str().unwrap()]);
    assert_eq!(end, End::Success, "{out}");
    fs::remove_file(it.bench.folder.join("log")).unwrap();
    rights(0o777);
    it.refused(&folder.join("other.bin"), "everybody can change the folder it would be in");
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 2);

    let mut flash = fs::read(it.bench.folder.join("flash")).unwrap();
    flash[0x2_0000] ^= 1;
    fs::write(it.bench.folder.join("flash"), &flash).unwrap();
    let (end, out, _) = it.bench.run("restore", &ports, &[file.to_str().unwrap()]);
    assert_eq!(end, End::Success, "{out}");
    // Only owners move things in a folder like the system's temporary one.
    rights(0o1777);
    let (end, out, _) = it.add_to(&folder.join("other.bin"));
    assert_eq!(end, End::Success, "{out}");
}

#[test]
fn a_place_that_takes_no_folder_is_refused() {
    let it = Try::new();
    let folder = it.bench.folder.join("locked");
    fs::create_dir(&folder).unwrap();
    fs::set_permissions(&folder, Permissions::from_mode(0o500)).unwrap();
    it.refused(&folder.join("new.bin"), "it cannot be made");
}
