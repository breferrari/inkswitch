//! What an owner is told of the two firmwares before the yes: their names, how far they were tried, and what they share.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use std::fs;

use inkswitch_core::releases::{releases, Firmware, Place};
use inkswitch_core::setup::{called, Called};
use inkswitch_core::shared::{self, From, Shared};
use inkswitch_core::tried::{is_older, tried, How, Tried};
use sha2::{Digest, Sha256};
use support::made::{firmware, firmware_of, holding};
use support::repository;

const MODEL: &str = "Some Reader";

fn new<'a>(name: &'a str, version: &'a str) -> Option<Called<'a>> {
    let some = |text: &'a str| Some(text).filter(|t| !t.is_empty());
    Some(Called { name: some(name), version: some(version), stays: false })
}

fn kept<'a>(name: &'a str, version: &'a str) -> Option<Called<'a>> {
    new(name, version).map(|c| Called { stays: true, ..c })
}

#[track_caller]
fn gives(two: [Option<Called>; 2], names: [&str; 2]) {
    assert_eq!(called(two).map(Option::unwrap_or_default), names);
}

#[test]
fn two_versions_of_one_firmware_get_two_names() {
    gives([new("One", "2.0"), new("Two", "2.0")], ["One", "Two"]);
    gives([new("One", "2.0"), new("One", "2.1")], ["One 2.0", "One 2.1"]);
    gives([kept("One", "2.1"), new("One", "2.0")], ["One", "One 2.0"]);
    gives([new("One", "2.0"), kept("One", "2.1")], ["One 2.0", "One"]);
    gives([kept("One", "2.0"), kept("One", "2.1")], ["One 2.0", "One 2.1"]);
    for (a, b) in [("2.0", "2.0"), ("", ""), ("2.0", "")] {
        gives([new("One", a), new("One", b)], ["One (first)", "One (second)"]);
    }
    gives([kept("One", "2.0"), new("One", "2.0")], ["One", "One (second)"]);
    gives([kept("One", "2.0"), new("One", "")], ["One", "One (second)"]);
}

#[test]
fn a_name_is_cut_and_never_what_tells_the_two_apart() {
    let long = "A firmware with a long, long nam";
    assert_eq!(long.len(), 32);
    let names = called([new(long, "10.20.30"), new(long, "10.20.31")]).map(Option::unwrap);
    assert!(names[0].ends_with(" 10.20.30") && names[1].ends_with(" 10.20.31") && names.iter().all(|n| n.len() <= 32));
    // The kept one may have the very name that the new one would get.
    gives([kept("One 2.0", "1.0"), new("One 2.0", "2.0")], ["One 2.0", "One 2.0 2.0"]);
    let version = "1".repeat(31);
    gives([new("One", &version), new("One", "2")], ["One (first)", "One (second)"]);
}

#[test]
fn who_says_no_name_is_asked_for_one() {
    gives([new("", "1.0"), new("One", "1.0")], ["", "One"]);
    gives([kept("", ""), new("", "")], ["", ""]);
    gives([kept("One", "1.0"), None], ["One", ""]);
    gives([new("not \u{e9} shown", ""), new("One", "")], ["", "One"]);
}

const RULES: &str = "library \"a_library\"\nversion \"One\" \"One version: \"\n";

/// `One` was seen in 2.1.0 on a reader, and in 2.0.0 in the emulator. Its build of the night was seen too.
fn known(this: &[u8]) -> Vec<Firmware> {
    let sum: String = Sha256::digest(this).iter().map(|b| format!("{b:02x}")).collect();
    let entry = |name: &str, channel: &str| {
        format!("[[firmware]]\nname = \"{name}\"\nproject = \"https://one.example\"\nlist = \"one/one\"\nchannel = \"{channel}\"\nfiles = {{ \"{MODEL}\" = \"*.bin\" }}\nupdate = \"of {name}\"\n")
    };
    let seen = |version: &str, sum: &str, on: &str| {
        format!("[[firmware.seen]]\nmodel = \"{MODEL}\"\nversion = \"{version}\"\nsha256 = \"{sum}\"\nproof = \"a\"\non = \"{on}\"\ndate = \"2027-01-31\"\n")
    };
    let other = "0".repeat(64);
    let text = [
        entry("One", "release"),
        seen("2.1.0", &sum, "reader"),
        seen("2.0.0", &other, "emulator"),
        entry("One nightly", "nightly"),
        seen("2.2.0-dev+abc", &other, "reader"),
    ];
    releases(&text.concat(), &[MODEL.to_owned()]).unwrap()
}

fn one(version: &str) -> Vec<u8> {
    holding(&[&format!("One version: {version}\0")])
}

fn of(image: &[u8]) -> Tried {
    tried(image, RULES, &known(&one("2.1.0")), MODEL)
}

#[test]
fn it_goes_by_the_file_and_then_by_what_the_file_says() {
    let how = |version: &str| of(&one(version)).how;
    assert_eq!(how("2.1.0"), How::ThisFile(Place::Reader));
    assert_eq!(how("2.0.0"), How::ThisVersion(Place::Emulator));
    assert_eq!(
        (how("2.2.0"), how("2.10.0"), how("1.9.0"), how("2.0.1")),
        (How::Newer, How::Newer, How::Never, How::Never)
    );
    assert_eq!(how("2.2.0-dev+abc"), How::ThisVersion(Place::Reader));
    assert_eq!(how("2.2.0-dev+abd"), How::Never, "one letter is another build");
    let nightly = of(&one("2.3.0-dev+x"));
    assert_eq!((nightly.firmware.as_deref(), nightly.update.as_deref()), (Some("One nightly"), Some("of One nightly")));
    let release = of(&one("2.2.0"));
    assert_eq!((release.firmware.as_deref(), release.update.as_deref()), (Some("One"), Some("of One")));
}

#[test]
fn an_older_version_is_said_to_be_that() {
    assert_eq!(of(&one("2.0.0")).older_than.as_deref(), Some("2.1.0"));
    assert_eq!(of(&one("1.0.0")).older_than.as_deref(), Some("2.1.0"));
    for version in ["2.1.0", "2.2.0", "2.0.0-rc1"] {
        assert_eq!(of(&one(version)).older_than, None, "{version}");
    }
    assert!(
        is_older("2.9.0", "2.10.0") && !is_older("2.10.0", "2.9.0") && !is_older("2.0", "2.0") && !is_older("x", "2.0")
    );
}

#[test]
fn what_the_file_does_not_say_is_not_known() {
    let library = of(&firmware("nothing", 0x2_0000));
    assert_eq!((library.how, library.firmware, library.update), (How::CannotTell, None, None));
    let other = of(&firmware_of("other", "nothing", 0x2_0000));
    assert_eq!((other.how, other.version.as_deref()), (How::CannotTell, Some("1.0")));
    let named = of(&firmware_of("One", "nothing", 0x2_0000));
    assert_eq!((named.how, named.firmware.as_deref()), (How::CannotTell, Some("One")), "a name and no version");
}

fn data() -> (String, Vec<Shared>) {
    let text = fs::read_to_string(repository().join("profiles/releases.toml")).unwrap();
    let all = read(&text).unwrap();
    (text, all)
}

fn read(text: &str) -> Result<Vec<Shared>, String> {
    shared::shared(text, &["CrossPoint", "CrossPoint nightly", "CrossInk", "Licorice"]).map_err(|e| e.to_string())
}

#[test]
fn what_two_share_is_known_for_two_versions_and_no_other() {
    let (_, all) = data();
    let [point, ink] = [("CrossPoint", "2.1.0"), ("CrossInk", "2.1.0")];
    let found = shared::of(&all, [point, ink]).unwrap();
    assert_eq!(shared::of(&all, [ink, point]), Some(found));
    assert_eq!((found.flash.from, found.card.from), (From::Source, From::Emulator));
    assert!(repository().join(&found.proof).exists());
    for other in
        [("CrossInk", "2.1.1"), ("CrossInk", "2.1"), ("CrossInk", ""), ("CrossPoint", "2.1.0"), ("Licorice", "2.1.0")]
    {
        assert_eq!(shared::of(&all, [point, other]), None, "{other:?}");
    }
}

#[test]
fn shared_data_that_does_not_fit_is_refused() {
    let (text, _) = data();
    for (from, to, why) in [
        ("other = { name = \"CrossInk\"", "other = { name = \"Nobody\"", "no known firmware"),
        ("other = { name = \"CrossInk\"", "other = { name = \"CrossPoint\"", "with itself"),
        ("from = \"source\"", "from = \"hearsay\"", "reader, emulator or source"),
        ("[shared.card]", "[shared.cards]", "card"),
    ] {
        assert_eq!(text.matches(from).count(), 1, "{from}");
        assert!(read(&text.replacen(from, to, 1)).unwrap_err().contains(why), "{why}");
    }
    let pair = &text[text.find("[[shared]]").unwrap()..];
    let turned = pair.replacen("one =", "x =", 1).replacen("other =", "one =", 1).replacen("x =", "other =", 1);
    assert!(read(&format!("{text}\n{turned}")).unwrap_err().contains("twice"));
}
