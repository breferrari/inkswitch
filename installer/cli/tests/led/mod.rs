//! What the page does with the rules, on a flash in memory.
#![allow(dead_code)]

use inkswitch_core::backup::{Description, Hashes};
use inkswitch_web::{names, Check, Choices, File, Lists, Next, Plan, Work};

use crate::sent::{made, sent, ADDRESS};
use crate::support::made::{built, firmware_of, installed, sold, FIRST, NEW_SECOND};
use crate::support::{profile, Reader};

pub const BLOCK: usize = 0x1_0000;

pub fn checked(reader: &Reader) -> Check {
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

pub fn description(flash: &[u8]) -> String {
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
pub fn planned(reader: &Reader, files: [Option<&[u8]>; 2]) -> (Result<Plan, String>, [String; 2]) {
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
pub struct Ended {
    pub end: Next,
    pub writes: Vec<(u32, u32)>,
}

/// Does what the page does. `cut` is the piece that breaks off after a quarter of it.
pub fn go(work: &mut Work, reader: &mut Reader, cut: Option<usize>) -> Ended {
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

/// The reader as sold with one firmware, with two after its own update, and with inkswitch, each running from either slot. And
/// readers on which nothing starts.
pub fn starts() -> Vec<(&'static str, Reader)> {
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
pub fn each(test: impl Fn(&str, &Reader, [Option<&[u8]>; 2]) + Sync) {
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

pub fn new() -> [Vec<u8>; 2] {
    [firmware_of("three", "3", 0x2_0000), firmware_of("four", "4", 0x4_0000)]
}

/// Which slots get a new firmware on this reader. One of a reader with a single firmware goes into the slot that is free.
pub fn wanted<'a>(name: &str, [three, four]: &'a [Vec<u8>; 2]) -> Vec<[Option<&'a [u8]>; 2]> {
    let (first, second, both) =
        ([Some(&three[..]), None], [None, Some(&three[..])], [Some(&three[..]), Some(&four[..])]);
    match name {
        "one in the first slot" => vec![second, both],
        "one in the second slot" => vec![first, both],
        _ => vec![first, second, both],
    }
}
