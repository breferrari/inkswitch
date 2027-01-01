//! An empty slot, and one that only looks empty.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use inkswitch_core::left::left;
use inkswitch_core::{Answers, Operation};
use support::made::{firmware, sold, SECOND};
use support::{profile, Reader};

fn found(reader: &Reader) -> Vec<bool> {
    let (all, mut answers) = (reader.overview("").0, Answers::default());
    loop {
        match left(&profile(), &answers, &all) {
            Ok(found) => return found,
            Err(Operation::ReadFlash(range)) => {
                let (from, length) = (range.offset() as usize, range.length() as usize);
                answers.flash(range, Some(reader.flash[from..from + length].to_vec()));
            }
            Err(other) => panic!("{other:?}"),
        }
    }
}

#[test]
fn a_slot_whose_beginning_is_gone_is_told_from_an_empty_one() {
    let (one, two) = (firmware("one", 0x9_0000), firmware("two", 0x9_0000));
    assert_eq!(found(&sold([Some(&one), None], [None, None])), [false, false]);
    let mut cut = sold([Some(&one), Some(&two)], [None, None]);
    cut.flash[SECOND..][..0x1_0000].fill(0xFF);
    assert_eq!(found(&cut), [false, true]);
    assert_eq!(found(&sold([Some(&one), Some(&two)], [None, None])), [false, false], "a whole firmware is none");
}
