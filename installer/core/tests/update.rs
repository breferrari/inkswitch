//! The list of writes that brings another build of inkswitch onto a reader, on a flash in memory.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use inkswitch_core::install::{self, Built};
use inkswitch_core::steps::{Part, Write};
use inkswitch_core::update::{fits, plan, Update, UpdateRefusal};
use inkswitch_core::{inside, Refusal, Report};
use support::made::{after, backup, built, firmware, installed, newer, seal, sold};
use support::{earlier_table, image, installed_table, marked_table, profile};

const MENU: usize = 0xF5_0000;

fn update(now: &[u8], build: &Built) -> Result<Update, UpdateRefusal> {
    plan(&profile(), &backup(now), build, "")
}

fn writes(update: &Update) -> &[Write] {
    update.steps.writes("yes").unwrap()
}

fn look(flash: &[u8]) -> Report {
    inside(&[profile()], "ESP32-S3", flash.to_vec())
}

#[test]
fn the_menu_app_first_and_nothing_else_is_touched() {
    for (slots, chosen) in [([true, true], 0), ([true, true], 1), ([true, false], 0)] {
        let (_, now) = installed(slots, chosen);
        let update = update(&now, &newer()).unwrap();
        let parts: Vec<Part> = writes(&update).iter().map(|w| w.part).collect();
        assert_eq!(parts, [Part::Menu, Part::Loader]);

        let flash = after(&now, writes(&update));
        let Built { loader, menu } = newer();
        assert!(flash.starts_with(&loader) && flash[MENU..].starts_with(&menu));
        // The table, nvs, otadata and both slots, and then the record, littlefs and coredump.
        assert!(flash[0x8000..MENU] == now[0x8000..MENU] && flash[0xFC_E000..] == now[0xFC_E000..]);
        assert_eq!(fits(&look(&flash), false), Ok(()));
        // The way back is the same command with the build from before.
        let back = self::update(&flash, &built()).unwrap();
        assert!(after(&flash, writes(&back)) == now);
    }
}

#[test]
fn only_what_differs_is_written() {
    let (_, now) = installed([true, true], 0);
    let parts = |build: &Built| -> Vec<Part> { writes(&update(&now, build).unwrap()).iter().map(|w| w.part).collect() };
    assert_eq!(parts(&built()), []);
    assert_eq!(update(&now, &newer()).unwrap().damaged, []);
    assert_eq!(parts(&Built { loader: newer().loader, ..built() }), [Part::Loader]);
    assert_eq!(parts(&Built { menu: newer().menu, ..built() }), [Part::Menu]);
}

/// A cut leaves anything in the place of its own write. The same list goes on there, also after the firmwares wrote to
/// what is theirs.
#[test]
fn it_goes_on_after_each_cut() {
    let (_, now) = installed([true, true], 0);
    let update = update(&now, &newer()).unwrap();
    let end = after(&now, writes(&update));
    let mut flash = now.clone();
    for (i, write) in writes(&update).iter().enumerate() {
        let mut cut = flash.clone();
        let middle = write.range().start + write.bytes.len() / 8192 * 4096;
        cut[write.range()].fill(0xFF);
        cut[write.range().start..middle].copy_from_slice(&write.bytes[..middle - write.range().start]);
        for own in [0x9000..0x1_0000, 0xFC_E000..0x100_0000] {
            cut[own].fill(0x77);
        }
        for cut in [flash.clone(), cut] {
            assert_eq!(fits(&look(&cut), false), Ok(()), "{i}");
            let begin = update.steps.done(backup(&now).before(), &cut).unwrap();
            let went_on = after(&cut, &writes(&update)[begin..]);
            assert!(
                begin == i && went_on[..0x9000] == end[..0x9000] && went_on[MENU..0xFC_E000] == end[MENU..0xFC_E000]
            );
        }
        write.apply(&mut flash);
    }
    assert_eq!(update.steps.done(backup(&now).before(), &end), Some(2));
    // Another build than the one that was cut.
    let mut other = end;
    other[MENU + 100] ^= 1;
    assert_eq!(update.steps.done(backup(&now).before(), &other), None);
}

/// The backup of the first run may be lost after a cut. A new one is of a reader without a whole loader or menu app.
#[test]
fn it_mends_a_damaged_loader_or_menu_app() {
    let (_, now) = installed([true, true], 0);
    for (at, part) in [(MENU, Part::Menu), (0, Part::Loader)] {
        let mut cut = now.clone();
        cut[at] = 0xFF;
        let update = update(&cut, &built()).unwrap();
        assert_eq!(writes(&update).iter().map(|w| w.part).collect::<Vec<_>>(), [part]);
        assert!(after(&cut, writes(&update)) == now);
    }
}

#[test]
fn what_it_refuses() {
    let (sold, now) = installed([true, true], 0);
    let refused = |flash: &[u8]| update(flash, &newer()).unwrap_err();
    assert_eq!(refused(&sold), UpdateRefusal::NoInkswitch);

    let mut other = now.clone();
    other[0x8000..0x8C00].copy_from_slice(&earlier_table());
    let why = refused(&other);
    assert_eq!(why, UpdateRefusal::Reader(vec![Refusal::OtherInkswitch]));

    // An install that was cut off before the table is none of its own cuts.
    let mut cut = now.clone();
    cut[0x8000..0x9000].copy_from_slice(&sold[0x8000..0x9000]);
    assert_eq!(fits(&look(&cut), false), Err(UpdateRefusal::NoInkswitch));

    let build = |change: &dyn Fn(&mut Built)| {
        let mut build = newer();
        change(&mut build);
        update(&now, &build).unwrap_err()
    };
    for damaged in [
        build(&|b| b.loader[300] ^= 1),
        build(&|b| b.menu[200] ^= 1),
        build(&|b| b.loader = b.menu.clone()),
        build(&|b| b.menu = b.loader.clone()),
        build(&|b| b.loader.clear()),
    ] {
        assert!(damaged.to_string().contains("not whole"), "{damaged}");
    }
    // The reader is only known to start with the flash settings that its loader has.
    let settings = build(&|b| {
        b.loader[2] ^= 1;
        seal(&mut b.loader);
    });
    assert!(settings.to_string().contains("flash settings"), "{settings}");
}

/// A cut can leave an image that begins and ends well, so its own checksum and hash have to say it.
#[test]
fn a_backup_of_a_damaged_reader_is_named() {
    let (_, now) = installed([true, true], 0);
    let whole = update(&now, &newer()).unwrap();
    for write in writes(&whole) {
        let mut cut = now.clone();
        // Inside the image: what is written goes on behind it.
        let length = if write.part == Part::Loader { built().loader.len() } else { built().menu.len() };
        cut[write.offset as usize + length - 40] ^= 1;
        assert_eq!(update(&cut, &newer()).unwrap().damaged, [write.part]);
    }
}

/// A reader with two firmwares from before the mark gets it with the next update, as the last write. Two versions of one
/// firmware are none: its own update filled the empty slot, and the next one needs the other.
#[test]
fn two_firmwares_are_kept_apart_from_now_on() {
    let (_, marked) = installed([true, true], 0);
    let mut old = marked.clone();
    old[0x8000..0x8C00].copy_from_slice(&installed_table());
    for (build, order) in [(newer(), vec![Part::Menu, Part::Loader, Part::Table]), (built(), vec![Part::Table])] {
        let got = update(&old, &build).unwrap();
        assert_eq!(writes(&got).iter().map(|w| w.part).collect::<Vec<_>>(), order);
        let names = got.apart.as_ref().map(|two| two.each_ref().map(|(name, _)| name.as_deref().unwrap()));
        assert_eq!(names, Some(["One", "Two"]));
        let flash = after(&old, writes(&got));
        assert!(flash[0x8000..0x8C00] == marked_table()[..] && flash[0x9000..MENU] == old[0x9000..MENU]);
        // Cut in the table, only a run that goes on may begin.
        let mut cut = flash.clone();
        cut[0x8000..0x9000].fill(0xFF);
        assert!(matches!(fits(&look(&cut), false), Err(UpdateRefusal::Reader(_))));
        assert_eq!(fits(&look(&cut), true), Ok(()));
        assert_eq!(got.steps.done(backup(&old).before(), &cut), Some(order.len() - 1));
    }
    assert_eq!(update(&marked, &newer()).unwrap().apart, None, "it has the mark already");

    // The same firmware in both slots, the second by its own update: the record does not know that one.
    let (_, mut one) = installed([true, false], 0);
    let app = |version: &str| {
        let mut image = image(Some("Solo"), version);
        seal(&mut image);
        image
    };
    for (at, version) in [(0x1_0000, "1.0"), (0x7B_0000, "1.1")] {
        let image = app(version);
        one[at..at + image.len()].copy_from_slice(&image);
    }
    let got = update(&one, &newer()).unwrap();
    assert_eq!((got.apart, got.steps.parts().collect::<Vec<_>>()), (None, vec![Part::Menu, Part::Loader]));

    // What the owner calls them does not count. And where the images say no name, they are taken for two.
    for (rules, apart) in [("", false), ("library \"a_library\"\nlibrary \"b_library\"\n", true)] {
        let images = [firmware("1.0", 5000), firmware("1.1", 9000)];
        let reader = sold([Some(&images[0]), Some(&images[1])], [Some((1, u32::MAX)), None]);
        let names = ["Mine", "Spare"].map(str::to_owned);
        let first = install::plan(&profile(), &reader.check().0, &backup(&reader.flash), &built(), &names, "").unwrap();
        let now = after(&reader.flash, first.steps.writes("yes").unwrap());
        assert!(now[0x8000..0x8C00] == installed_table()[..]);
        let got = plan(&profile(), &backup(&now), &newer(), rules).unwrap();
        assert_eq!(got.apart.is_some(), apart, "{rules}");
    }
}
