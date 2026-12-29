//! The names of the files on the card, against the test data that `common/` reads too.
#![allow(clippy::unwrap_used)]

mod support;

use std::fs;

use inkswitch_core::card::file_name;
use support::repository;

#[test]
fn a_file_has_the_same_name_as_in_the_menu() {
    let text = fs::read_to_string(repository().join("common/testdata/file-names.txt")).unwrap();
    let mut cases = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let texts: Vec<&str> = line.split('"').collect();
        assert_eq!(file_name(texts[1]).unwrap_or_default(), texts[3], "{}", texts[1]);
        cases += 1;
    }
    assert!(cases >= 14, "{cases}");
}
