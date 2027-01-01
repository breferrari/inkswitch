//! What a file is that an owner gives, and which of the chosen firmwares it can be.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use std::fs;

use inkswitch_core::add::AddRefusal;
use inkswitch_core::overview::{Slot, Update};
use inkswitch_core::package::PackageRefusal;
use inkswitch_core::picked::{compare, may_be_one, Compared, Picked, PickedRefusal};
use inkswitch_core::releases::{releases, Firmware, Offered};
use inkswitch_core::setup::{against, against_keeping, SetupRefusal};
use sha2::{Digest, Sha256};
use support::made::{firmware, holding, images, installed, package, seal, sold};
use support::{mark_of_another, marks, profile, repository, Reader};

const RULES: &str = "library \"a_library\"\nversion \"Known\" \"Known version: \"\n";
const UNDEFINED: u32 = u32::MAX;

fn known() -> Vec<Firmware> {
    let text = fs::read_to_string(repository().join("profiles/releases.toml")).unwrap();
    releases(&text, &[profile().model]).unwrap()
}

fn picked(file: &[u8]) -> Result<Picked, PickedRefusal> {
    Picked::new(&profile(), Reader::as_sold().revisions(), &known(), &marks(), file)
}

fn sum(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

/// An image that calls itself by this name and version.
fn called(name: &str, version: &str) -> Vec<u8> {
    let mut image = firmware("called", 0x2_0000);
    for (at, text) in [(48, version), (80, name)] {
        image[at..at + 32].fill(0);
        image[at..at + text.len()].copy_from_slice(text.as_bytes());
    }
    seal(&mut image);
    image
}

#[test]
fn an_app_and_a_package_are_told_apart_and_only_the_app_is_taken() {
    let app = called("mine", "1.2");
    let alone = picked(&app).unwrap();
    assert_eq!((alone.from_package, alone.sha256), (false, sum(&app)));
    assert_eq!(alone.called(RULES), (Some("mine".to_owned()), Some("1.2".to_owned())));
    let packed = package(&app);
    let from = picked(&packed).unwrap();
    assert_eq!((from.from_package, from.sha256), (true, sum(&packed)));
    assert_eq!(from.firmware, alone.firmware, "the loader and the table are left out");
}

#[test]
fn what_is_no_firmware_for_this_reader_is_refused_with_the_reason() {
    let app = firmware("one", 0x2_0000);
    let mut other_chip = app.clone();
    other_chip[12] = 5;
    let mut damaged = app.clone();
    damaged[5000] ^= 1;
    let too_long = firmware("long", 0x7B_0000);
    let (_, flash) = installed([true, true], 0);
    let room = 0x7A_0000;
    for (file, why) in [
        (b"a text".to_vec(), PickedRefusal::Firmware(AddRefusal::NotAnImage)),
        (Vec::new(), PickedRefusal::Firmware(AddRefusal::NotAnImage)),
        (b"PK\x03\x04and so on".to_vec(), PickedRefusal::Archive),
        (other_chip, PickedRefusal::Firmware(AddRefusal::OtherChip)),
        (damaged, PickedRefusal::Firmware(AddRefusal::Damaged)),
        (too_long.clone(), PickedRefusal::Firmware(AddRefusal::TooLong { bytes: too_long.len(), room })),
        (flash, PickedRefusal::Package(PackageRefusal::Backup)),
        (vec![0xFF; (16 << 20) + 1], PickedRefusal::TooLong),
    ] {
        assert_eq!(picked(&file).unwrap_err(), why);
    }
    assert!(may_be_one(&profile(), 16 << 20) && !may_be_one(&profile(), (16 << 20) + 1));
}

/// It goes by what the file is, so there is no name to give that would let it pass.
#[test]
fn a_firmware_that_was_not_seen_to_work_is_refused_by_what_it_is() {
    let all = known();
    let why = all.iter().flat_map(|f| &f.not_seen_to_work).next().expect("releases.toml has one").clone();
    let like_it = called(why.app_name.as_deref().unwrap(), &why.version);
    for file in [package(&like_it), like_it.clone()] {
        let refusal = picked(&file).unwrap_err();
        let PickedRefusal::NotSeenToWork { is_that_file: false, version, way } = &refusal else {
            panic!("{refusal:?}")
        };
        assert_eq!((version, way), (&why.version, &why.way));
        assert!(refusal.to_string().ends_with(&why.way), "it says the way there is: {refusal}");
    }
    // The very file, whatever it calls itself.
    let mut by_sum = all;
    let app = firmware("nothing says so", 0x2_0000);
    by_sum.iter_mut().flat_map(|f| &mut f.not_seen_to_work).next().unwrap().app_sha256 = Some(sum(&app));
    let got = Picked::new(&profile(), Reader::as_sold().revisions(), &by_sum, &marks(), &app);
    assert!(matches!(got, Err(PickedRefusal::NotSeenToWork { is_that_file: true, .. })));
}

fn listed(release: &str, name: &str, sha256: u8) -> Offered {
    Offered { release: release.to_owned(), name: name.to_owned(), size: 9, sha256: [sha256; 32] }
}

/// A project with a list, and one without.
fn two_projects() -> [Firmware; 2] {
    let model = profile().model;
    let head = "project = \"https://f.example\"\nupdate = \"not known\"\n";
    let text = format!(
        "[[firmware]]\nname = \"F\"\nchannel = \"release\"\nlist = \"a/b\"\nfiles = {{ {model:?} = \"f-*-ours.bin\" }}\n{head}\
         [[firmware]]\nname = \"N\"\nchannel = \"nightly\"\nfiles = {{ {model:?} = \"https://f.example\" }}\n{head}\
         [[firmware.seen]]\nmodel = {model:?}\nversion = \"1\"\nsha256 = {:?}\nproof = \"p.md\"\non = \"reader\"\ndate = \"2026-01-31\"\n",
        "07".repeat(32),
    );
    releases(&text, &[model]).unwrap().try_into().unwrap()
}

/// "No answer" is not "no checksum", and neither is "not this file".
#[test]
fn a_file_is_compared_with_the_projects_list() {
    let model = profile().model;
    let [with_list, without] = two_projects();
    let list = [listed("2.0", "f-2-ours.bin", 1), listed("2.0", "f-2-other.bin", 2), listed("1.0", "f-1-ours.bin", 3)];
    let of = |list, sum| compare(&with_list, &model, list, &[sum; 32]);
    assert_eq!(of(Some(&list[..]), 1), Compared::Same(&list[0]));
    assert_eq!(of(Some(&list[..]), 3), Compared::Same(&list[2]), "an older release is one too");
    assert_eq!(of(Some(&list[..]), 2), Compared::Another, "it is for another model");
    assert_eq!(of(Some(&list[..]), 9), Compared::Another);
    assert_eq!(of(Some(&[]), 1), Compared::Another);
    assert_eq!(of(None, 1), Compared::NoAnswer);
    for list in [None, Some(&list[..])] {
        assert_eq!(compare(&without, &model, list, &[1; 32]), Compared::NoList);
    }
}

#[test]
fn a_file_that_was_tried_names_a_firmware_only_where_there_is_no_list() {
    let model = profile().model;
    let app = firmware("one", 0x2_0000);
    let [mut with_list, mut without] = two_projects();
    let it = picked(&package(&app)).unwrap();
    assert!(!it.was_tried_as(&without, &model));
    without.seen[0].app_sha256 = Some(sum(&app));
    assert!(it.was_tried_as(&without, &model) && picked(&app).unwrap().was_tried_as(&without, &model));
    with_list.seen.clone_from(&without.seen);
    assert!(!it.was_tried_as(&with_list, &model));
}

#[test]
fn the_newest_file_is_the_one_with_the_highest_version_and_no_early_one() {
    let model = profile().model;
    let [with_list, without] = two_projects();
    let newest = |list: &[Offered]| with_list.by_version(&model, list).first().map(|file| file.release.clone());
    let list = [
        listed("3.0rc", "f-3rc-ours.bin", 1),
        listed("v1.10.1", "f-1.10.1-ours.bin", 2), // a later fix of an older one
        listed("v2.0", "f-2-other.bin", 3),
        listed("v1.9.9", "f-1.9.9-ours.bin", 4),
        listed("nightly", "f-n-ours.bin", 5),
        listed("", "f-e-ours.bin", 6),
    ];
    assert_eq!(newest(&list).as_deref(), Some("v1.10.1"));
    assert_eq!(list[1].version(), "1.10.1");
    assert_eq!((newest(&list[..1]), newest(&[])), (None, None));
    let same = [listed("1.0", "f-1-ours.bin", 1), listed("v1.0", "f-1b-ours.bin", 2)];
    assert_eq!(newest(&same).as_deref(), Some("1.0"), "the first of two");
    assert!(without.by_version(&model, &list).is_empty());
}

/// The names come from the network, and the address goes into the page.
#[test]
fn an_address_has_nothing_in_it_but_plain_names() {
    let address = |release, name| listed(release, name, 1).address("a/b");
    let base = "https://github.com/a/b/releases/download";
    assert_eq!(address("v2.1.0", "f-2_1.bin"), Some(format!("{base}/v2.1.0/f-2_1.bin")));
    assert_eq!(address("2.1.0+b1", "f.bin"), Some(format!("{base}/2.1.0%2Bb1/f.bin")));
    for bad in ["", "..", ".x", "a/b", "a b", "a?b", "a#b", "a%2fb", "a\"b", "\u{e9}", "a\nb", "a:b"] {
        assert_eq!((address(bad, "f.bin"), address("1", bad)), (None, None), "{bad:?}");
    }
}

fn slots(reader: &Reader) -> [Slot; 2] {
    reader.overview(RULES).0.slots.try_into().unwrap()
}

/// What `plan` refuses later is told at the choice.
#[test]
fn what_cannot_stay_is_known_from_the_slots() {
    let all = known();
    let model = profile().model;
    let why = all.iter().flat_map(|f| &f.not_seen_to_work).next().unwrap().clone();
    let (one, bad) = (firmware("one", 9000), called(why.app_name.as_deref().unwrap(), &why.version));
    let keeping = |reader: &Reader| {
        let slots = slots(reader);
        [0u8, 1].map(|number| against_keeping(&slots[usize::from(number)], number, &model, &all))
    };
    let got = keeping(&sold([Some(&one), Some(&bad)], [Some((1, 2)), None]));
    assert_eq!(got[0], None);
    let Some(SetupRefusal::NotSeenToWork { slot: 1, version, .. }) = &got[1] else { panic!("{got:?}") };
    assert_eq!(version, &why.version);
    let undone = sold([Some(&one), Some(&images()[1])], [Some((1, 2)), Some((2, 4))]);
    assert_eq!(slots(&undone)[1].update, Some(Update::Undone));
    assert_eq!(keeping(&undone), [None, Some(SetupRefusal::Undone(1))]);
    assert_eq!(keeping(&sold([Some(&one), None], [Some((1, 2)), None])), [None, None], "an empty slot");
}

#[test]
fn no_choice_begins_on_a_reader_with_an_update_on_trial() {
    let [one, two] = images();
    let says = |reader: &Reader| against(&reader.overview(RULES).0).map(|why| why.to_string());
    assert_eq!(says(&sold([Some(&one), Some(&two)], [Some((1, 2)), Some((2, UNDEFINED))])), None);
    let on_trial = says(&sold([Some(&one), Some(&two)], [Some((1, 2)), Some((2, 1))])).unwrap();
    assert!(on_trial.contains("second slot has not said yet that it works"), "{on_trial}");
    // Where nothing starts, a new firmware helps, and a trial of what is not whole says nothing.
    for entries in [[None, None], [Some((1, 2)), Some((2, 1))]] {
        assert_eq!(says(&sold([None, None], entries)), None);
    }
}

/// Whatever its name, whether a list of a project came or not, and also in a full package.
#[test]
fn a_file_with_the_mark_of_another_model_is_refused() {
    let mark = mark_of_another();
    let app = holding(&[&mark.text]);
    for file in [app.clone(), package(&app)] {
        let why = picked(&file).unwrap_err();
        assert_eq!(why, PickedRefusal::ForAnother { mark: mark.clone(), picked: profile().model });
        for said in [&mark.model, &mark.text, &profile().model] {
            assert!(why.to_string().contains(said), "{why}");
        }
    }
    assert!(picked(&holding(&[])).is_ok());
}
