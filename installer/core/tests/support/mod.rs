//! A reader made of the test data in `common/testdata/` and of the profile. No byte of it is from a real flash.
#![allow(dead_code, clippy::unwrap_used, clippy::expect_used, clippy::panic)]

pub mod made;

use std::fs;
use std::path::PathBuf;

use inkswitch_core::marks::{self, Mark};
use inkswitch_core::overview::{overview, Next, Overview};
use inkswitch_core::{Answers, FlashId, FlashRange, Operation, Profile, Report, Revisions, SecurityInfo, Step};
use md5::{Digest, Md5};

/// Each source file of the core and its text, those in folders too.
pub fn sources() -> Vec<(PathBuf, String)> {
    let (mut found, mut open) = (Vec::new(), vec![repository().join("installer/core/src")]);
    while let Some(path) = open.pop() {
        if path.is_dir() {
            open.extend(fs::read_dir(path).unwrap().map(|entry| entry.unwrap().path()));
        } else {
            let text = fs::read_to_string(&path).unwrap();
            found.push((path, text));
        }
    }
    found
}

pub fn repository() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The cases of a file in `common/testdata/`: each with its name and its other lines.
pub fn cases(file: &str) -> Vec<(String, Vec<String>)> {
    let text = fs::read_to_string(repository().join("common/testdata").join(file)).unwrap();
    let mut cases: Vec<(String, Vec<String>)> = Vec::new();
    for line in text.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
        match line.strip_prefix("case ") {
            Some(name) => cases.push((name.to_owned(), Vec::new())),
            None => cases.last_mut().unwrap().1.push(line.to_owned()),
        }
    }
    cases
}

pub fn unhex(text: &str) -> Vec<u8> {
    (0..text.len() / 2).map(|i| u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap()).collect()
}

/// The value of `key` in a case.
pub fn value<'a>(lines: &'a [String], key: &str) -> Option<&'a str> {
    lines.iter().find_map(|l| l.strip_prefix(key)?.strip_prefix(' '))
}

/// The bytes that an image case gives, with their offsets.
pub fn pieces(lines: &[String]) -> Vec<(usize, Vec<u8>)> {
    let data = lines.iter().filter_map(|l| l.strip_prefix('@')?.split_once(' '));
    data.map(|(at, hex)| (at.parse().unwrap(), unhex(hex))).collect()
}

/// The two files of the first and only profile.
pub fn profile_texts() -> (String, String) {
    let entries = fs::read_dir(repository().join("profiles")).unwrap().map(|e| e.unwrap().path());
    let folder = entries.filter(|p| p.is_dir()).min().unwrap();
    let read = |name: &str| fs::read_to_string(folder.join(name)).unwrap();
    (read("reader.toml"), read("partitions.csv"))
}

/// The first and only profile, with its table.
pub fn profile() -> Profile {
    let (toml, csv) = profile_texts();
    Profile::parse(&toml, &csv).unwrap()
}

/// The marks of `profiles/models.toml`.
pub fn marks() -> Vec<Mark> {
    marks::marks(&fs::read_to_string(repository().join("profiles/models.toml")).unwrap()).unwrap()
}

/// The first mark of another model than the profile's.
pub fn mark_of_another() -> Mark {
    marks().into_iter().find(|mark| mark.model != profile().model).unwrap()
}

pub fn table(entries: &[(u8, u8, u32, u32, &str)]) -> Vec<u8> {
    let mut out = Vec::new();
    for (kind, subtype, offset, size, label) in entries {
        let mut entry = vec![0xAA, 0x50, *kind, *subtype];
        entry.extend(offset.to_le_bytes());
        entry.extend(size.to_le_bytes());
        entry.extend(label.as_bytes());
        entry.resize(32, 0);
        out.extend(entry);
    }
    let sum = Md5::digest(&out);
    out.extend([0xEB, 0xEB]);
    out.extend([0xFF; 14]);
    out.extend(sum);
    out.resize(0xC00, 0xFF);
    out
}

/// The profile's shipped table, with the types that its partitions have by their names.
pub fn shipped_table(profile: &Profile) -> Vec<u8> {
    let kind = |name: &str| match name {
        "nvs" => (1, 2),
        "otadata" => (1, 0),
        "app0" => (0, 0x10),
        "app1" => (0, 0x11),
        "coredump" => (1, 3),
        _ => (1, 0x82),
    };
    let entries: Vec<_> =
        profile.shipped.iter().map(|(n, at, size)| (kind(n).0, kind(n).1, *at, *size, n.as_str())).collect();
    table(&entries)
}

pub fn installed_table() -> Vec<u8> {
    table_of("the-table-that-is-installed")
}

/// The same with both slots marked as read-only.
pub fn marked_table() -> Vec<u8> {
    table_of("slots-that-are-read-only")
}

fn table_of(name: &str) -> Vec<u8> {
    let cases = cases("tables.txt");
    let (_, lines) = cases.iter().find(|c| c.0 == name).unwrap();
    let mut bytes = unhex(&lines.iter().filter_map(|l| l.strip_prefix('@')).collect::<String>());
    bytes.resize(0xC00, 0xFF);
    bytes
}

/// The table that inkswitch wrote until 2026-12-28, with a smaller menu app. No profile has it any more.
pub fn earlier_table() -> Vec<u8> {
    table(&[
        (1, 2, 0x9000, 0x5000, "nvs"),
        (1, 0, 0xE000, 0x2000, "otadata"),
        (0, 0x10, 0x1_0000, 0x7C_0000, "app0"),
        (0, 0x11, 0x7D_0000, 0x7C_0000, "app1"),
        (0, 0, 0xF9_0000, 0x3_E000, "menu"),
        (1, 0x40, 0xFC_E000, 0x2000, "iswrec"),
        (1, 0x82, 0xFD_0000, 0x1_4000, "littlefs"),
        (1, 3, 0xFE_4000, 0x1_C000, "coredump"),
    ])
}

/// A small image: a header, one segment with `text` in it, the checksum's block and a hash.
pub fn image(name: Option<&str>, text: &str) -> Vec<u8> {
    let mut out = vec![0xE9, 1, 2, 0x4F];
    out.resize(24, 0);
    out[12] = 9;
    out[23] = 1;
    out.extend([0x20, 0, 0, 0x3C, 0, 1, 0, 0]);
    let mut segment = vec![0; 256];
    if let Some(name) = name {
        segment[..4].copy_from_slice(&0xABCD_5432_u32.to_le_bytes());
        segment[16..19].copy_from_slice(b"1.0");
        segment[48..48 + name.len()].copy_from_slice(name.as_bytes());
    }
    segment[100..100 + text.len()].copy_from_slice(text.as_bytes());
    out.extend(segment);
    out.resize(out.len() + 16 - out.len() % 16, 0);
    out.extend([0x5A; 32]);
    out
}

/// What a reader answers.
#[derive(Clone)]
pub struct Reader {
    pub security: Option<SecurityInfo>,
    pub flash_id: Option<FlashId>,
    /// The write-protect word, the data words 1 to 3, data word 0, and the three words with the revisions.
    pub fuses: [Option<u32>; 8],
    pub flash: Vec<u8>,
    /// Reading fails from here on.
    pub readable: usize,
    /// Nor can these be read, once `check` is through.
    pub gaps: Vec<std::ops::Range<usize>>,
}

pub const FUSES: [u32; 8] =
    [0x6000_702C, 0x6000_7034, 0x6000_7038, 0x6000_703C, 0x6000_7030, 0x6000_7040, 0x6000_7050, 0x6000_706C];

impl Reader {
    /// As it is sold, with two released firmwares.
    ///
    /// Recorded from one reader, in `docs/proofs/p1-read-restore.md`: the chip and its revision, the flash's id, the
    /// security information and the data words 1 to 3 of the fuses. Made: the write-protect word, data word 0 and the
    /// words with the revisions, which were not read from it, and the whole flash.
    pub fn as_sold() -> Self {
        let mut reader = Self {
            security: Some(SecurityInfo { flags: 0, crypt_count: 0, chip_id: 9 }),
            flash_id: Some(FlashId { manufacturer: 0x20, device: 0x4018, revision: "v0.2".to_owned() }),
            fuses: [Some(0), Some(0x0000_D1F5), Some(0), Some(0x0000_0100), Some(0), Some(0), Some(2 << 24), Some(1)],
            flash: vec![0xFF; 16 << 20],
            readable: usize::MAX,
            gaps: Vec::new(),
        };
        reader.put(0, &image(None, "a loader"));
        reader.put(0x8000, &shipped_table(&profile()));
        reader.released(0x1_0000, "released-names-itself-1");
        reader.released(0x7F_0000, "released-does-not-name-itself");
        reader
    }

    /// With inkswitch on it.
    pub fn installed() -> Self {
        let mut reader = Self::as_sold();
        reader.flash[0x9000..].fill(0xFF);
        reader.put(0, &image(None, "[x] inkswitch loader: reset"));
        reader.put(0x8000, &installed_table());
        reader.released(0x1_0000, "released-names-itself-1");
        reader.put(0xF5_0000, &image(Some("inkswitch_menu"), ""));
        reader
    }

    pub fn put(&mut self, at: usize, bytes: &[u8]) {
        self.flash[at..at + bytes.len()].copy_from_slice(bytes);
    }

    pub fn released(&mut self, slot: usize, case: &str) {
        for (at, bytes) in pieces(&cases("images.txt").iter().find(|c| c.0 == case).unwrap().1) {
            self.put(slot + at, &bytes);
        }
    }

    /// What add and restore ask of the chip.
    pub fn revisions(&self) -> Option<Revisions> {
        Revisions::of(&self.answers().1)
    }

    /// Asks until there is a report. Also gives every question.
    pub fn check(&self) -> (Report, Vec<Operation>) {
        let (report, _, asked) = self.asked();
        (report, asked)
    }

    /// What an owner sees, and every question for it after those of `check`.
    pub fn overview(&self, rules: &str) -> (Overview, Vec<(FlashRange, Option<u8>)>) {
        let (mut answers, mut asked) = (self.answers().1, Vec::new());
        loop {
            match overview(&profile(), &answers, rules, &marks()) {
                Next::Done(overview) => return (overview, asked),
                Next::Ask { operation: Operation::ReadFlash(range), slot } => {
                    assert!(!asked.iter().any(|(r, _)| *r == range), "asked twice: {range:?}");
                    asked.push((range, slot));
                    let (from, to) = (range.offset() as usize, (range.offset() + range.length()) as usize);
                    let is_readable = to <= self.readable && !self.gaps.iter().any(|g| from < g.end && g.start < to);
                    answers.flash(range, is_readable.then(|| self.flash[from..to].to_vec()));
                }
                Next::Ask { operation, .. } => panic!("{operation:?}"),
            }
        }
    }

    fn answers(&self) -> (Report, Answers) {
        let (report, answers, _) = self.asked();
        (report, answers)
    }

    fn asked(&self) -> (Report, Answers, Vec<Operation>) {
        let (mut answers, mut asked) = (Answers::default(), Vec::new());
        loop {
            let operation = match inkswitch_core::check(&[profile()], &answers) {
                Step::Done(report) => return (*report, answers, asked),
                Step::Ask(operation) => operation,
            };
            assert!(!asked.contains(&operation), "asked twice: {operation:?}");
            asked.push(operation);
            match operation {
                Operation::SecurityInfo => answers.security(self.security),
                Operation::FlashId => answers.flash_id(self.flash_id.clone()),
                Operation::ReadFuse(r) => {
                    let i = FUSES.iter().position(|f| *f == r.address()).expect("a fuse word of the eight");
                    answers.fuse(r, self.fuses[i]);
                }
                Operation::ReadFlash(r) => {
                    let (from, to) = (r.offset() as usize, (r.offset() + r.length()) as usize);
                    answers.flash(r, (to <= self.readable).then(|| self.flash[from..to].to_vec()));
                }
            }
        }
    }
}
