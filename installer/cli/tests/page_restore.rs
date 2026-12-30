//! What the page is led through for a restore, and what the command line leaves on the same reader.
#![cfg(all(unix, feature = "untried"))]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod sent;
#[path = "../../core/tests/support/mod.rs"]
mod support;

use inkswitch_core::backup::{Description, Hashes};
use inkswitch_web::{Check, Next, Plan, Work};
use sent::{made, sent, ADDRESS};
use support::made::installed;
use support::{profile, repository, Reader};

const PIECE: usize = 0x1_0000;
/// The address that the reader of the tests gives, as a description has it.
const OURS: &str = "02:00:00:00:00:ab";

fn description(flash: &[u8], change: impl Fn(&mut Description)) -> String {
    let mut description = Description {
        model: profile().model,
        chip: "ESP32-S3".to_owned(),
        revision: "v0.2".to_owned(),
        mac: OURS.to_owned(),
        date: "2027-01-31".to_owned(),
        esptool: "a test".to_owned(),
        hashes: Hashes::of(flash),
    };
    change(&mut description);
    description.to_text()
}

fn checked(reader: &Reader) -> Check {
    let model = inkswitch_web::models().unwrap().into_iter().find(|m| m.works).unwrap();
    let mut check = Check::new(&model.brand, &model.name).unwrap();
    while let Some(question) = check.next() {
        check.answer(sent(reader, &question));
    }
    check
}

fn plan(reader: &Reader, backup: &[u8], change: impl Fn(&mut Description)) -> Result<Plan, String> {
    checked(reader).restore(backup.to_vec(), &description(backup, change))
}

fn sold() -> Reader {
    made(Reader::as_sold(), |_| {})
}

/// Does what the page does. `cut` is the write that breaks off after a quarter of its piece.
fn go(work: &mut Work, reader: &mut Reader, source: &[u8], cut: Option<usize>) -> (Next, Vec<u32>) {
    let mut writes = Vec::new();
    loop {
        let next = work.next().unwrap();
        assert_eq!(work.next().as_ref(), Some(&next), "the same one until it is answered");
        let range = next.offset as usize..(next.offset as usize).saturating_add(next.length as usize);
        match next.kind.as_str() {
            "word" => {
                let at = ADDRESS.iter().position(|a| *a == next.offset).unwrap();
                work.word(Some([0xAB_u32, 0x0200][at].to_le_bytes().to_vec()));
            }
            "ready" => work.done(),
            "compare" => {
                let bytes = work.bytes();
                assert_eq!(bytes.len(), range.len());
                work.holds(reader.flash[range] == bytes);
            }
            "write" => {
                assert_eq!((next.source.as_deref(), next.tries), (Some("backup"), 3));
                assert!([next.offset, next.length].iter().all(|n| n.is_multiple_of(0x1000)));
                reader.flash[range.clone()].fill(0xFF);
                if cut == Some(writes.len()) {
                    let end = range.start + PIECE / 4;
                    reader.flash[range.start..end].copy_from_slice(&source[range.start..end]);
                    work.failed("the cable is out");
                } else {
                    reader.flash[range.clone()].copy_from_slice(&source[range]);
                    work.done();
                }
                writes.push(next.offset);
            }
            _ => return (next, writes),
        }
    }
}

#[test]
fn a_restore_brings_the_reader_back() {
    let backup = sold().flash;
    let ours = made(Reader::installed(), |_| {});
    let mut no_loader = made(Reader::as_sold(), |r| r.flash[..0x1000].fill(0));
    let mut no_table = made(Reader::installed(), |r| r.flash[0x8000..0x9000].fill(0xFF));
    for reader in [&mut ours.clone(), &mut no_loader, &mut no_table] {
        let plan = plan(reader, &backup, |_| {}).unwrap();
        let told = plan.restored().unwrap();
        assert_eq!(
            (told.date.as_str(), told.other_model, told.inkswitch.as_deref()),
            ("2027-01-31", None, Some("absent"))
        );
        assert!(plan.can_begin() && told.doubts.is_empty() && told.overview.unwrap().slots.len() == 2);
        assert!(plan.sets().is_none());
        let mut work = plan.begin("yes").unwrap();
        assert_eq!(work.ranges(), [0, 0x100_0000]);
        let (end, writes) = go(&mut work, reader, &backup, None);
        assert_eq!((end.kind.as_str(), writes.first()), ("done", Some(&0)));
        assert!(reader.flash == backup);
    }
    // And one with inkswitch in it, onto the reader as it was sold.
    let mut reader = sold();
    let plan = plan(&reader, &ours.flash, |_| {}).unwrap();
    assert_eq!(plan.restored().unwrap().inkswitch.as_deref(), Some("whole"));
    assert_eq!(go(&mut plan.begin("yes").unwrap(), &mut reader, &ours.flash, None).0.kind, "done");
    assert!(reader.flash == ours.flash);
}

#[test]
fn a_cut_leaves_a_reader_that_the_next_visit_finishes() {
    let backup = sold().flash;
    for cut in [0, 1, 2] {
        let mut reader = made(Reader::installed(), |r| r.flash[0xFF_0000] ^= 1);
        let mut work = plan(&reader, &backup, |_| {}).unwrap().begin("yes").unwrap();
        let (end, _) = go(&mut work, &mut reader, &backup, Some(cut));
        assert_eq!((end.kind.as_str(), end.state.as_deref()), ("stopped", Some("may-not-start")));
        assert_eq!(end.why.as_deref(), Some("the cable is out"));
        assert_eq!(work.next(), Some(end), "the end stays the end");
        // A firmware ran in between, and wrote which slot starts.
        reader.flash[0xE000] ^= 1;
        let mut again = plan(&reader, &backup, |_| {}).unwrap().begin("yes").unwrap();
        assert_eq!(go(&mut again, &mut reader, &backup, None).0.kind, "done");
        assert!(reader.flash == backup, "cut {cut}");
    }
}

#[test]
fn what_may_not_go_to_this_reader_is_refused_before_the_yes() {
    let backup = sold().flash;
    let why = |reader: &Reader, flash: &[u8], change: &dyn Fn(&mut Description)| {
        plan(reader, flash, change).err().unwrap_or_else(|| panic!("it was taken"))
    };
    let half = made(Reader::installed(), |r| r.flash[0xF5_0000..0xF5_1000].fill(0xFF)).flash;
    assert!(why(&sold(), &half, &|_| {}).contains("middle of an install"));
    assert!(why(&sold(), &backup, &|d| d.chip = "ESP32-C3".to_owned()).contains("another chip"));
    assert!(why(&sold(), &backup[..0x80_0000], &|_| {}).contains("not as long"));
    assert!(why(&sold(), &backup, &|d| d.hashes.sha256 = "0".repeat(64)).contains("changed after"));
    let check = checked(&sold());
    assert!(check.restore(backup.clone(), "nothing").is_err());
    let locked = made(Reader::as_sold(), |r| r.fuses[2] = Some(1 << 20));
    assert!(!checked(&locked).can_restore() && plan(&locked, &backup, |_| {}).is_err());
    let mut record = std::fs::read(repository().join("common/testdata/record-v1.bin")).unwrap();
    record[4] = 2;
    let crc = inkswitch_core::crc32(&record[..248]).to_le_bytes();
    record[248..].copy_from_slice(&crc);
    let later = made(Reader::installed(), |r| r.put(0xFC_E000, &record));
    assert!(!checked(&later).can_restore(), "a later inkswitch is only read");
}

/// The address decides whose backup it is, and the model that its description names does not.
#[test]
fn only_the_address_says_whose_backup_it_is() {
    let (backup, mut reader) = (sold().flash, made(Reader::installed(), |_| {}));
    let named = plan(&reader, &backup, |d| d.model = "Another One".to_owned()).unwrap();
    assert_eq!(named.restored().unwrap().other_model.as_deref(), Some("Another One"));

    let before = reader.flash.clone();
    for (other, words) in [("02:00:00:00:00:ac", true), (OURS, false)] {
        let mut work = plan(&reader, &backup, |d| d.mac = other.to_owned()).unwrap().begin("yes").unwrap();
        let (end, writes) = if words {
            go(&mut work, &mut reader, &backup, None)
        } else {
            work.next();
            work.word(None);
            (work.next().unwrap(), Vec::new())
        };
        assert_eq!((end.kind.as_str(), end.state.as_deref(), writes.len()), ("stopped", Some("untouched"), 0));
        let why = end.why.unwrap();
        assert!(!why.contains("02:00") && !why.contains("ab"), "{why}");
        assert!(reader.flash == before);
    }
    assert_eq!(go(&mut named.begin("YES").unwrap(), &mut reader, &backup, None).0.kind, "done");
}

#[test]
fn without_the_yes_there_is_no_work() {
    let (_, slots) = installed([true, true], 0);
    for typed in ["", "no", "y", "yes please"] {
        assert!(plan(&sold(), &slots, |_| {}).unwrap().begin(typed).is_none(), "{typed}");
    }
}
