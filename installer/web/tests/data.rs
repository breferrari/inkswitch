//! The data that the page gets.
#![allow(clippy::unwrap_used)]

use inkswitch_web::{models, releases};

#[test]
fn the_readers_come_with_those_that_work_first() {
    let all = models().unwrap();
    assert!(all[0].works && all[0].why_not.is_none() && !all[0].questions.is_empty());
    assert!(all.iter().all(|m| m.works != m.why_not.is_some()));
    assert!(all.iter().any(|m| !m.works));
}

#[test]
fn there_are_two_releases_for_the_drawn_menu() {
    let all = releases().unwrap();
    assert!(all.iter().filter(|f| !f.nightly && !f.seen.is_empty()).count() >= 2);
    assert!(all.iter().all(|f| f.project.starts_with("https://")));
}
