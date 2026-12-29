//! Every list of writes that an addition can have on made flashes, against `add_lists.txt`. A change of a list shows there
//! as a difference, and is on purpose or a fault. To write that file again: `UPDATE_LISTS=1 cargo test --test add_lists`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use std::fmt::Write as _;
use std::{env, fs, path::Path};

use inkswitch_core::add::{plan, Released};
use sha2::{Digest, Sha256};
use support::made::{backup, entry, firmware, images, installed, FIRST, NEW_SECOND, OTADATA};
use support::{profile, Reader};

/// What otadata has: the sequence and the state of its first entry.
const OTADATAS: [(&str, Option<(u32, u32)>); 5] = [
    ("names nothing", None),
    ("names slot 1", Some((3, u32::MAX))),
    ("names slot 2", Some((4, u32::MAX))),
    ("names slot 1, new", Some((3, 0))),
    ("names slot 2, on trial", Some((4, 1))),
];

/// The bytes that a slot in this state holds.
fn slot(state: &str, image: &[u8]) -> Vec<u8> {
    let mut bytes = image.to_vec();
    match state {
        "empty" => bytes.fill(0xFF),
        "damaged" => bytes[image.len() / 2] ^= 1,
        "cut off" => bytes[4096..].fill(0xFF),
        _ => {}
    }
    bytes
}

fn lists() -> String {
    let (_, base) = installed([true, true], 0);
    let released = Released::new(&profile(), Reader::as_sold().revisions(), &firmware("three", 0x2_0000)).unwrap();
    let mut text = String::new();
    for (otadata, named) in OTADATAS {
        for first in ["whole", "damaged", "cut off", "empty"] {
            for second in ["whole", "damaged", "cut off", "empty"] {
                let mut now = base.clone();
                now[OTADATA..OTADATA + 0x2000].fill(0xFF);
                if let Some((sequence, state)) = named {
                    let entry = entry(sequence, state);
                    now[OTADATA..OTADATA + entry.len()].copy_from_slice(&entry);
                }
                for (at, state, image) in [(FIRST, first, &images()[0]), (NEW_SECOND, second, &images()[1])] {
                    now[at..at + image.len()].copy_from_slice(&slot(state, image));
                }
                let backup = backup(&now);
                for asked in [None, Some(0), Some(1)] {
                    let option = asked.map_or("no --slot".to_owned(), |s| format!("--slot {}", s + 1));
                    write!(text, "otadata {otadata}; slot 1 {first}; slot 2 {second}; {option}:").unwrap();
                    match plan(&profile(), &backup, &released, "Three", asked, "") {
                        Err(why) => writeln!(text, " refused, {why:?}").unwrap(),
                        Ok(addition) => {
                            for write in addition.steps.writes("yes").unwrap() {
                                let hash = Sha256::digest(&write.bytes);
                                let hash: String = hash[..4].iter().map(|b| format!("{b:02x}")).collect();
                                let (part, at, length) = (write.part, write.offset, write.bytes.len());
                                write!(text, " {part:?} {at:#x}+{length:#x} {hash};").unwrap();
                            }
                            text.push('\n');
                        }
                    }
                }
            }
        }
    }
    text
}

#[test]
fn the_lists_are_as_written_down() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/add_lists.txt");
    let now = lists();
    if env::var_os("UPDATE_LISTS").is_some() {
        fs::write(&file, &now).unwrap();
    }
    let before = fs::read_to_string(&file).unwrap();
    let differ = before.lines().zip(now.lines()).filter(|(a, b)| a != b);
    let differ: Vec<String> = differ.map(|(a, b)| format!("- {a}\n+ {b}")).collect();
    assert!(differ.is_empty() && before == now, "{} lists differ:\n{}", differ.len(), differ.join("\n"));
}
