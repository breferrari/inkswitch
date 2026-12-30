//! The version of a firmware is found as the boot menu finds it. The C search has the same cases, and the file says how to
//! read them.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use std::fs;

use inkswitch_core::names::version;
use support::{repository, value};

fn file(name: &str) -> String {
    fs::read_to_string(repository().join(name)).unwrap()
}

#[test]
fn the_same_versions_as_the_boot_menu() {
    let text = file("common/testdata/versions.txt");
    let rules: Vec<&str> = text.lines().filter_map(|l| l.strip_prefix("rule ")).collect();
    let cases: Vec<Vec<String>> =
        text.split("\ncase ").skip(1).map(|case| case.lines().map(str::to_owned).collect()).collect();
    for case in &cases {
        let mut image = vec![0xFF; 16384];
        for line in case.iter().skip(1).filter_map(|l| l.strip_prefix("at ")) {
            let (at, text) = line.split_once(' ').unwrap();
            let (at, text) = (at.parse::<usize>().unwrap(), text.replace("\\n", "\n") + "\0");
            image[at..at + text.len()].copy_from_slice(text.as_bytes());
        }
        let value = |key| value(&case[1..], key);
        let own = value("project").zip(value("described"));
        let got = version(value("name").unwrap(), own, &image, &rules.join("\n"));
        assert_eq!(got.as_deref(), value("want"), "{}", case[0]);
    }
    assert_eq!(cases.len(), 17);
    // A firmware that is known gets its case.
    for rule in file("profiles/firmwares.txt").lines().filter(|l| l.starts_with("version ")) {
        let name = format!("name {}", rule.split('"').nth(1).unwrap());
        assert!(rules.contains(&rule) && cases.iter().flatten().any(|l| *l == name), "{rule}");
    }
}
