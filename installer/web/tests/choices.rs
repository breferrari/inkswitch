//! What the page asks before there is a file: which names go, and what is said of a version.
#![allow(clippy::unwrap_used)]

use inkswitch_web::{models, name_fault, names, Check, Lists};

#[test]
fn a_name_that_the_menu_cannot_show_says_why() {
    let fault = |first, second| name_fault(first, second);
    assert_eq!(fault("One", "Two"), None);
    assert_eq!(fault("One", ""), None, "an empty box has no name");
    assert_eq!(fault("", ""), None);
    assert_eq!(fault("One", "Zwölf \u{263A}").as_deref(), Some("ö"), "the first sign that does not go");
    assert_eq!(fault("One", "One").as_deref(), Some("same"));
    assert_eq!(fault(&"a".repeat(33), "").as_deref(), Some("long"));
}

#[test]
fn two_new_ones_with_the_same_name_are_told_apart() {
    let model = models().unwrap().into_iter().find(|m| m.works).unwrap();
    let check = Check::new(&model.brand, &model.name).unwrap();
    let two = |new: [&str; 2], versions: [&str; 2]| {
        names(&check, new.map(str::to_owned).to_vec(), versions.map(str::to_owned).to_vec())
    };
    assert_eq!(two(["A", "B"], ["1.0", "1.0"]), ["A", "B"]);
    assert_eq!(two(["A", "A"], ["1.0", "2.0"]), ["A 1.0", "A 2.0"]);
    assert_eq!(two(["A", "A"], ["", ""]), ["A (first)", "A (second)"]);
    assert_eq!(two(["", "A"], ["", ""]), ["", "A"], "nothing is there, and nothing comes");
}

#[test]
fn a_version_that_nobody_tried_is_told_from_one_that_worked() {
    let model = models().unwrap().into_iter().find(|m| m.works).unwrap();
    let mut lists = Lists::new(&model.brand, &model.name).unwrap();
    assert!(
        lists.offers().iter().all(|offer| offer.is_untried == (offer.which == "nightly")),
        "without a list only the build of the night"
    );
    assert!(lists.offers().iter().all(|offer| offer.about.is_some()));

    // The pattern and the version that worked, from the data: no firmware is named here.
    let repository = lists.wanted().remove(0);
    let data = include_str!("../../../profiles/releases.toml");
    let entry = || data.lines().skip_while(|line| !line.contains(&repository));
    let quoted =
        |start: &str, at| entry().find(|l| l.starts_with(start)).unwrap().split('"').nth(at).unwrap().to_owned();
    let (pattern, worked) = (quoted("files", 3), quoted("version", 1));
    lists.came(&repository);
    for (version, byte) in [(worked.as_str(), "aa"), ("99.0", "bb")] {
        lists.add(&repository, version, &pattern.replace('*', version), 9.0, &format!("sha256:{}", byte.repeat(32)));
    }
    let said: Vec<_> = lists
        .offers()
        .into_iter()
        .filter(|o| o.version.is_some())
        .map(|o| (o.version.unwrap(), o.is_untried))
        .collect();
    assert_eq!(said, [("99.0".to_owned(), true), (worked, false)]);
}
