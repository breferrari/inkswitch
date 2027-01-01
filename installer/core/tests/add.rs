//! The list of writes of an addition, on a flash in memory.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use inkswitch_core::add::{check_name, fits, plan, AddRefusal, Addition, Held, Released};
use inkswitch_core::apart::Keeps;
use inkswitch_core::record::{decode, encode, Record, Sector};
use inkswitch_core::steps::{Part, Write};
use inkswitch_core::{inside, table, Inkswitch};
use support::made::{
    after, backup, built, entry, firmware, images, installed, named, seal, undone, FIRST, NEW_SECOND, OTADATA,
};
use support::{installed_table, marked_table, profile, Reader};

const RECORD: usize = 0xFC_E000;
const SLOTS: [usize; 2] = [FIRST, NEW_SECOND];
const UNDEFINED: u32 = u32::MAX;

fn new() -> Vec<u8> {
    firmware("three", 0x2_0000)
}

fn released(file: &[u8]) -> Result<Released, AddRefusal> {
    Released::new(&profile(), Reader::as_sold().revisions(), file)
}

fn addition(now: &[u8], slot: Option<u8>) -> Result<Addition, AddRefusal> {
    plan(&profile(), &backup(now), &released(&new()).unwrap(), "Three", slot, "")
}

fn writes(addition: &Addition) -> &[Write] {
    addition.steps.writes("yes").unwrap()
}

fn held(slot: u8, name: &str) -> Held {
    Held { slot, name: Some(name.to_owned()) }
}

/// The record that counts, and its place.
fn record(flash: &[u8]) -> Option<(usize, Record)> {
    let read = |at: usize| match decode(&flash[at..at + 4096]) {
        Sector::Valid(record) => Some((at, *record)),
        _ => None,
    };
    [RECORD, RECORD + 4096].into_iter().filter_map(read).max_by_key(|(_, r)| r.sequence)
}

fn with_record(flash: &mut [u8], change: impl FnOnce(&mut Record)) {
    let (at, mut record) = record(flash).unwrap();
    change(&mut record);
    let bytes = encode(&record).unwrap();
    flash[at..at + bytes.len()].copy_from_slice(&bytes);
}

/// With its checksum and its hash made to fit again.
fn changed(mut image: Vec<u8>, change: impl FnOnce(&mut Vec<u8>)) -> Vec<u8> {
    change(&mut image);
    seal(&mut image);
    image
}

#[test]
fn the_order_for_each_slot() {
    use Part::{Choice, Firmware, Record};
    let cases = [
        (0, None, 1, vec![Firmware(1), Record]),
        (1, None, 0, vec![Firmware(0), Record]),
        (0, Some(1), 1, vec![Firmware(1), Record]),
        (0, Some(0), 0, vec![Choice(1), Record, Firmware(0), Record]),
        (1, Some(1), 1, vec![Choice(0), Record, Firmware(1), Record]),
    ];
    for (chosen, asked, slot, order) in cases {
        let (_, now) = installed([true, true], chosen);
        let got = addition(&now, asked).unwrap();
        let parts: Vec<Part> = writes(&got).iter().map(|w| w.part).collect();
        assert_eq!(parts, order, "chosen {chosen}, asked for {asked:?}");
        let names = [held(0, "One"), held(1, "Two")];
        let (to, other) = (usize::from(slot), usize::from(1 - slot));
        assert_eq!((got.slot, &got.stays, got.goes.as_ref()), (slot, &names[other], Some(&names[to])));
        assert_eq!((got.chosen, got.named), (u8::try_from(chosen).ok(), true));

        let flash = after(&now, writes(&got));
        assert!(flash[SLOTS[to]..].starts_with(&new()));
        assert_eq!(named(&flash), Some(u32::from(1 - slot)), "what starts is not the firmware that stays");
        let (_, record) = record(&flash).unwrap();
        assert_eq!((record.chosen, record.slots[to].name.as_str()), (1 - slot, "Three"));
        assert_eq!(record.slots[to].sha256[..], new()[new().len() - 32..]);
        assert!(flash[SLOTS[other]..].starts_with(&images()[other]) && !record.slots[other].name.is_empty());
        // The loader and the table, nvs, the other slot, the menu app, and the partitions at the end.
        let end = [0x7B_0000, 0xF5_0000][other];
        for own in [0..OTADATA, SLOTS[other]..end, 0xF5_0000..RECORD, 0xFD_0000..0x100_0000] {
            assert!(flash[own.clone()] == now[own.clone()], "{own:x?} was touched");
        }
        assert_eq!(inside(&[profile()], "ESP32-S3", flash).inkswitch, Some(Inkswitch::Whole));
    }
}

/// The new one is in none of the states the one that starts, and the one that stays is whole in all of them.
#[test]
fn the_firmware_that_stays_starts_after_each_cut() {
    for (chosen, asked) in [(0, None), (1, None), (0, Some(0)), (1, Some(1))] {
        let (_, now) = installed([true, true], chosen);
        starts_after_each_cut(&now, &addition(&now, asked).unwrap());
    }
}

/// If the chosen slot holds no whole firmware, a cut in the first write may leave it chosen, as it was before.
fn starts_after_each_cut(now: &[u8], got: &Addition) {
    let mut flash = now.to_vec();
    for write in writes(got) {
        assert_eq!(write.needs.is_some(), matches!(write.part, Part::Firmware(_)), "{:?}", write.part);
        if let Some(needs) = &write.needs {
            assert!(flash[needs.offset as usize..].starts_with(&needs.bytes), "{:?}", write.part);
        }
        for part in [0, 16, 4096, write.bytes.len() / 2, write.bytes.len()] {
            let (mut cut, range) = (flash.clone(), write.range());
            let part = part.min(range.len());
            cut[range.clone()].fill(0xFF);
            cut[range.start..range.start + part].copy_from_slice(&write.bytes[..part]);
            let starts = named(&cut).expect("otadata names no slot") as usize;
            let as_before = !got.goes_whole && matches!(write.part, Part::Choice(_)) && named(&cut) == named(now);
            let whole = cut[SLOTS[starts]..].starts_with(&images()[starts]);
            assert!(whole || (as_before && part < write.bytes.len()), "{:?} cut at {part}", write.part);
            assert!(!matches!(write.part, Part::Firmware(slot) if usize::from(slot) == starts));
            assert!(got.steps.done(backup(now).before(), &cut).is_some(), "no run goes on after {:?}", write.part);
        }
        write.apply(&mut flash);
    }
    assert_eq!(got.steps.done(backup(now).before(), &flash), Some(got.steps.count()));
}

/// After a cut before the last write the menu app may open, and write the record as often as it likes.
#[test]
fn a_record_that_the_menu_wrote_in_the_middle_does_not_count() {
    for (chosen, asked) in [(0, None), (1, Some(1))] {
        let (_, now) = installed([true, true], chosen);
        let got = addition(&now, asked).unwrap();
        let (last, first) = writes(&got).split_last().unwrap();
        let mut flash = after(&now, first);
        for sector in [RECORD, RECORD + 4096] {
            let (_, mut wrong) = record(&flash).unwrap();
            wrong.sequence += 5;
            "Wrong".clone_into(&mut wrong.slots[usize::from(got.slot)].name);
            let bytes = encode(&wrong).unwrap();
            flash[sector..sector + bytes.len()].copy_from_slice(&bytes);
        }
        assert_eq!(got.steps.done(backup(&now).before(), &flash), Some(first.len()));
        last.apply(&mut flash);
        assert!(flash == after(&now, writes(&got)));
        assert_eq!(record(&flash).unwrap().1.slots[usize::from(got.slot)].name, "Three");
    }
}

#[test]
fn into_an_empty_slot() {
    let (_, now) = installed([true, false], 0);
    let got = addition(&now, None).unwrap();
    assert_eq!((got.slot, got.stays, got.goes), (1, held(0, "One"), None));
    assert_eq!(addition(&now, Some(0)), Err(AddRefusal::OtherNotWhole(1)));
}

/// The stock firmware writes a font over the start of the other slot.
#[test]
fn over_something_that_is_no_firmware() {
    for (chosen, slot) in [(0, 1), (1, 0)] {
        let (_, mut now) = installed([true, true], chosen);
        now[SLOTS[slot]..SLOTS[slot] + 0x1_0000].fill(b'F');
        let got = addition(&now, None).unwrap();
        assert_eq!(usize::from(got.slot), slot);
        starts_after_each_cut(&now, &got);
        assert!(after(&now, writes(&got))[SLOTS[slot]..].starts_with(&new()));
    }
}

/// With no entry that counts the loader opens the menu at each start. After an addition the firmware that stays starts.
#[test]
fn otadata_that_names_no_slot() {
    let (_, mut now) = installed([true, true], 0);
    now[OTADATA..OTADATA + 0x2000].fill(0xFF);
    for asked in [None, Some(0), Some(1)] {
        let got = addition(&now, asked).unwrap();
        assert_eq!((got.slot, got.chosen), (asked.unwrap_or(1), None));
        assert_eq!(writes(&got)[0].part, Part::Choice(1 - got.slot));
        assert_eq!(named(&after(&now, writes(&got))), Some(u32::from(1 - got.slot)));
    }
}

/// The slot that otadata names holds nothing that starts, and the other one does.
#[test]
fn a_chosen_slot_without_a_whole_firmware() {
    for (chosen, state) in [(0, "damaged"), (1, "damaged"), (0, "cut off"), (1, "cut off"), (0, "empty"), (1, "empty")]
    {
        let (_, mut now) = installed([true, true], chosen);
        let (slot, length) = (u8::try_from(chosen).unwrap(), images()[chosen as usize].len());
        let bytes = &mut now[SLOTS[chosen as usize]..][..length];
        match state {
            "damaged" => bytes[length / 2] ^= 1,
            "cut off" => bytes[4096..].fill(0xFF),
            _ => bytes.fill(0xFF),
        }
        let got = addition(&now, None).unwrap();
        let what = format!("slot {slot} {state}");
        assert_eq!((got.slot, got.stays.slot, got.chosen), (slot, 1 - slot, Some(slot)), "{what}");
        assert_eq!((got.goes.is_some(), got.goes_whole), (state != "empty", false), "{what}");
        assert_eq!(got, addition(&now, Some(slot)).unwrap(), "{what}: not as with --slot");
        assert_eq!(addition(&now, Some(1 - slot)), Err(AddRefusal::OtherNotWhole(slot)), "{what}");
        starts_after_each_cut(&now, &got);
    }
}

/// The menu app tells of an undone update once. One from before is no news, and every other entry may still become some.
#[test]
fn the_record_keeps_which_updates_were_undone() {
    for state in [3, 4] {
        for asked in [0, 1] {
            let (_, mut now) = installed([true, true], 0);
            now[OTADATA + 0x1000..][..32].copy_from_slice(&entry(4, state));
            let got = addition(&now, Some(asked)).unwrap();
            let mut flash = now.clone();
            for write in writes(&got) {
                write.apply(&mut flash);
                if write.part == Part::Record {
                    assert_eq!(record(&flash).unwrap().1.otadata_seen, undone(&flash), "state {state}, slot {asked}");
                }
            }
            // With the first slot asked for, the second one's entry takes the place of the undone one.
            assert_eq!(undone(&flash)[1], if asked == 1 { 4 } else { u32::MAX });
        }
    }
}

#[test]
fn a_record_that_is_damaged_or_later() {
    let (_, now) = installed([true, true], 0);
    let mut gone = now.clone();
    gone[RECORD..RECORD + 0x2000].fill(0);
    let got = addition(&gone, None).unwrap();
    assert!(!got.named);
    let (_, new) = record(&after(&gone, writes(&got))).unwrap();
    assert_eq!((new.chosen, new.slots[1].name.as_str()), (0, "Three"));
    assert_eq!(new.slots[0].name, got.stays.name.unwrap());
    assert_eq!(new.slots[0].sha256[..], images()[0][images()[0].len() - 32..]);

    // A firmware is missing, and its hash is known. After it, neither is there.
    let (at, mut missing) = record(&now).unwrap();
    (missing.layout_changed, missing.displaced, missing.displaced_sha256) = (true, "Gone".to_owned(), [7; 32]);
    let bytes = encode(&missing).unwrap();
    let mut with_hash = now.clone();
    with_hash[at..at + bytes.len()].copy_from_slice(&bytes);
    let (_, new) = record(&after(&with_hash, writes(&addition(&with_hash, None).unwrap()))).unwrap();
    assert_eq!((new.layout_changed, new.displaced.as_str(), new.displaced_sha256), (false, "", [0; 32]));

    let mut later = now;
    // Beside ours, which still counts for the loader.
    let at = if record(&later).unwrap().0 == RECORD { RECORD + 4096 } else { RECORD };
    let ours = if at == RECORD { RECORD + 4096 } else { RECORD };
    later.copy_within(ours..ours + 252, at);
    later[at + 4] = 2;
    let crc = inkswitch_core::crc32(&later[at..at + 248]).to_le_bytes();
    later[at + 248..at + 252].copy_from_slice(&crc);
    assert_eq!(addition(&later, None), Err(AddRefusal::RecordLater));
}

/// Both slots get what their owner wants in them, so the menu tells of no loss any more.
#[test]
fn a_firmware_that_an_update_had_overwritten_is_forgotten() {
    let (_, mut now) = installed([true, true], 0);
    with_record(&mut now, |record| {
        record.layout_changed = true;
        "Lost".clone_into(&mut record.displaced);
    });
    let got = addition(&now, None).unwrap();
    let (_, record) = record(&after(&now, writes(&got))).unwrap();
    assert_eq!((record.layout_changed, record.displaced.as_str()), (false, ""));
}

#[test]
fn what_is_no_image_to_add() {
    let good = new();
    let word = |at: usize, value: u16| changed(new(), |i| i[at..at + 2].copy_from_slice(&value.to_le_bytes()));
    let with = |more: &[u8]| [&good[..], more].concat();
    let mut damaged = good.clone();
    damaged[5000] ^= 1;
    let long = firmware("long", 0x7A_0000);
    let cases = [
        (vec![], AddRefusal::NotAnImage),
        (b"PK and more, as in an archive".to_vec(), AddRefusal::NotAnImage),
        (good[..good.len() - 1].to_vec(), AddRefusal::Damaged),
        (good[..1000].to_vec(), AddRefusal::Damaged),
        (damaged, AddRefusal::Damaged),
        (word(12, 5), AddRefusal::OtherChip),
        // Its lowest and its highest revision.
        (word(15, 3), AddRefusal::OtherRevision),
        (word(17, 1), AddRefusal::OtherRevision),
        (changed(new(), |i| i[32..36].fill(0)), AddRefusal::NoApp),
        (built().menu, AddRefusal::Menu),
        (with(&[0xFF, 0xFF, 0]), AddRefusal::MoreBehind),
        (long.clone(), AddRefusal::TooLong { bytes: long.len(), room: 0x7A_0000 }),
    ];
    for (file, why) in cases {
        assert_eq!(released(&file), Err(why));
    }
    for sound in [with(&[0xFF; 100]), word(15, 2), word(17, 2), word(17, u16::MAX), word(17, 199)] {
        assert!(released(&sound).unwrap().has_hash());
    }
    // What fills the file up is not written.
    let (_, now) = installed([true, true], 0);
    let filled = released(&with(&[0xFF; 100])).unwrap();
    let got = plan(&profile(), &backup(&now), &filled, "Three", None, "").unwrap();
    assert_eq!(got, addition(&now, None).unwrap());
    assert_eq!(Released::new(&profile(), None, &good), Err(AddRefusal::UnknownRevision));
}

/// Its header says that it carries none.
fn without_hash(mut image: Vec<u8>) -> Vec<u8> {
    image[23] = 0;
    image.truncate(image.len() - 32);
    image
}

/// What the owner hears of a firmware that a run before put there. `file` is the one that they give now.
#[test]
fn a_firmware_that_no_backup_has() {
    let (_, now) = installed([true, true], 0);
    let four = firmware("four", 0x2_0000);
    let unsaved = |file: &[u8], there: &[u8]| {
        let (backup, released) = (backup(&now), released(file).unwrap());
        let got = plan(&profile(), &backup, &released, "Three", None, "").unwrap();
        let mut reader = now.clone();
        reader[NEW_SECOND..NEW_SECOND + there.len()].copy_from_slice(there);
        got.unsaved(&backup, &released, &reader, "")
    };
    // The place was erased, and half of the image is written.
    let half = |image: &[u8]| {
        let mut seen = image[..image.len() / 2].to_vec();
        seen.resize(image.len(), 0xFF);
        seen
    };
    let known = Held { slot: 1, name: Some("a_library".to_owned()) };
    assert_eq!(unsaved(&new(), &four), Some(known.clone()));
    assert_eq!(unsaved(&new(), &without_hash(four.clone())), Some(known.clone()));
    // A piece whose checksum fits by chance. To say too much is better here than to say nothing.
    let lucky = |image: Vec<u8>| {
        let mut image = without_hash(image);
        let segment = u32::from_le_bytes(image[28..32].try_into().unwrap()) as usize;
        // The checksum's byte is erased in the piece.
        image[1000] ^= half(&image)[32..32 + segment].iter().fold(0xEF ^ 0xFF, |sum, byte| sum ^ byte);
        let end = image.len() - 1;
        image[end] = image[32..32 + segment].iter().fold(0xEF, |sum, byte| sum ^ byte);
        image
    };
    assert_eq!(unsaved(&new(), &half(&lucky(four.clone()))), Some(known));
    for (what, file, there) in [
        ("as in the backup", new(), images()[1].clone()),
        ("the given file", new(), new()),
        ("a piece of the given file", new(), half(&new())),
        ("a piece of another file", new(), half(&four)),
        ("a piece of the given file, which has no hash", without_hash(new()), half(&without_hash(new()))),
        ("the same, and its checksum fits by chance", lucky(new()), half(&lucky(new()))),
        ("a piece of another file, which has no hash", new(), half(&without_hash(four))),
        ("erased", new(), vec![0xFF; 0x2_0000]),
    ] {
        assert_eq!(unsaved(&file, &there), None, "{what}");
    }
}

#[test]
fn an_image_without_a_hash() {
    let image = released(&without_hash(new())).unwrap();
    assert!(!image.has_hash());
    let (_, now) = installed([true, true], 0);
    let got = plan(&profile(), &backup(&now), &image, "Three", None, "").unwrap();
    let (_, record) = record(&after(&now, writes(&got))).unwrap();
    assert_eq!((record.slots[1].name.as_str(), record.slots[1].sha256), ("Three", [0; 32]));
}

#[test]
fn a_reader_that_is_not_ready() {
    let (sold, now) = installed([true, true], 0);
    assert_eq!(addition(&sold, None), Err(AddRefusal::NoInkswitch));
    let mut damaged = now.clone();
    damaged[FIRST + 5000] ^= 1;
    assert_eq!(addition(&damaged, Some(1)), Err(AddRefusal::OtherNotWhole(0)));
    assert_eq!(addition(&damaged, Some(0)).unwrap().stays, held(1, "Two"));
    for state in [0, 1] {
        let mut trial = now.clone();
        trial[OTADATA..OTADATA + 32].copy_from_slice(&entry(40, state));
        assert_eq!(addition(&trial, None), Err(AddRefusal::OnTrial(1)), "state {state}");
        trial[OTADATA..OTADATA + 32].copy_from_slice(&entry(40, UNDEFINED));
        assert_eq!(addition(&trial, None).unwrap().slot, 0);
    }
}

#[test]
fn a_name() {
    let (_, now) = installed([true, true], 0);
    let named = |name: &str, slot| plan(&profile(), &backup(&now), &released(&new()).unwrap(), name, slot, "");
    assert_eq!(named("One", None), Err(AddRefusal::SameName));
    assert!(named("Two", None).is_ok(), "the one that goes may give its name");
    for bad in ["", "a name that is longer than 32 letters", "Lesegerät", "two\nlines"] {
        assert_eq!(check_name(bad), Err(AddRefusal::Name(bad.to_owned())));
        assert_eq!(named(bad, None), Err(AddRefusal::Name(bad.to_owned())));
    }
    let own = |name: &str| {
        let at = 32 + 48;
        released(&changed(new(), |i| {
            i[at..at + 32].fill(0);
            i[at..at + name.len()].copy_from_slice(name.as_bytes());
        }))
        .unwrap()
    };
    let rules = "library \"a_library\"\nversion \"Known\" \"three\"\n";
    assert_eq!(own("its-own").suggested(rules).as_deref(), Some("its-own"));
    assert_eq!(own("a_library").suggested(rules).as_deref(), Some("Known"));
    assert_eq!(own("a_library").suggested("library \"a_library\"").as_deref(), None);
}

/// A reader from before the mark, or with one firmware, gets it as the last write. Cut before that, both firmwares start.
#[test]
fn it_marks_both_slots_at_the_end() {
    let (_, mut old) = installed([true, true], 0);
    old[0x8000..0x8C00].copy_from_slice(&installed_table());
    let (_, one) = installed([true, false], 0);
    assert!(one[0x8000..0x8C00] == installed_table()[..], "one firmware keeps the empty slot for its updates");
    for now in [old, one] {
        let got = addition(&now, Some(1)).unwrap();
        let (last, before) = writes(&got).split_last().unwrap();
        assert!(last.part == Part::Table && before.iter().all(|w| w.part != Part::Table));
        let flash = after(&now, writes(&got));
        assert!(flash[0x8000..0x8C00] == marked_table()[..]);
        assert_eq!(inside(&[profile()], "ESP32-S3", flash.clone()).inkswitch, Some(Inkswitch::Whole));
        // A second one goes over the first without a write of the table.
        let again = plan(&profile(), &backup(&flash), &released(&new()).unwrap(), "Four", Some(0), "").unwrap();
        assert!(writes(&again).iter().all(|w| w.part != Part::Table));
        // A run after a cut inside the table goes on there.
        let mut cut = after(&now, before);
        for part in [0, 40, 256] {
            cut[0x8000..0x9000].fill(0xFF);
            cut[0x8000..0x8000 + part].copy_from_slice(&last.bytes[..part]);
            let report = inside(&[profile()], "ESP32-S3", cut.clone());
            assert!(matches!(fits(&report, false), Err(AddRefusal::Reader(_))), "cut at {part}");
            assert_eq!(fits(&report, true), Ok(()), "cut at {part}");
            assert_eq!(got.steps.done(backup(&now).before(), &cut), Some(before.len()), "cut at {part}");
        }
    }
}

/// The small partition keeps the type it has on this reader: only the flags and the checksum change.
#[test]
fn the_mark_changes_nothing_else_in_the_table() {
    let (_, mut now) = installed([true, false], 0);
    let mut parts = table::parse(&now[0x8000..0x8C00], 16 << 20).partitions;
    parts.iter_mut().find(|p| p.label == "littlefs").unwrap().subtype = 0x82;
    let bytes = table::build(&parts).unwrap();
    now[0x8000..0x8000 + bytes.len()].copy_from_slice(&bytes);
    let flash = after(&now, writes(&addition(&now, None).unwrap()));
    let got = table::parse(&flash[0x8000..0x8C00], 16 << 20).partitions;
    for (was, is) in parts.iter().zip(&got) {
        let flags = if was.kind == 0 && was.subtype >= 0x10 { table::READONLY } else { 0 };
        assert_eq!(is, &table::Partition { flags, ..was.clone() });
    }
    assert_eq!(parts.len(), got.len());
}

/// The version of ESP-IDF says whether a firmware knows the mark, for the one that comes and for the one that stays.
#[test]
fn whether_a_firmware_keeps_to_the_mark() {
    let with = |image: Vec<u8>, idf: &[u8]| {
        changed(image, |i| {
            i[32 + 112..32 + 144].fill(0);
            i[32 + 112..32 + 112 + idf.len()].copy_from_slice(idf);
        })
    };
    for (idf, keeps) in [(&b"v5.5.5"[..], Keeps::Yes), (b"v4.4.7-dirty", Keeps::No), (b"", Keeps::Unknown)] {
        assert_eq!(released(&with(new(), idf)).unwrap().keeps(), keeps);
        let (_, mut now) = installed([true, true], 0);
        let one = with(images()[0].clone(), idf);
        now[SLOTS[0]..SLOTS[0] + one.len()].copy_from_slice(&one);
        assert_eq!(addition(&now, Some(1)).unwrap().stays_keeps, keeps);
    }
}
