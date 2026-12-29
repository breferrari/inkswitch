//! What is taken from a maker's full package, and what is refused.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use inkswitch_core::add::Released;
use inkswitch_core::package::{firmware as taken, PackageRefusal};
use support::made::{backup, firmware, images, installed, seal};
use support::{image, profile, table, Reader};

const FLASH: u32 = 16 << 20;
const APP: usize = 0x1_0000;
const SECOND: u32 = 0x7F_0000;

/// The partitions of a package: its settings, and two places for a firmware.
const TABLE: [(u8, u8, u32, u32, &str); 4] = [
    (1, 2, 0x9000, 0x5000, "nvs"),
    (1, 0, 0xE000, 0x2000, "otadata"),
    (0, 0x10, 0x1_0000, 0x7E_0000, "app0"),
    (0, 0x11, SECOND, 0x7E_0000, "app1"),
];

/// A package with these bytes where the first firmware belongs. It ends with them, as a maker's does.
fn package(app: &[u8]) -> Vec<u8> {
    let mut file = firmware("a loader", 9000);
    file[32..36].fill(0); // a loader has no app description
    file.resize(APP, 0xFF);
    let table = table(&TABLE);
    file[0x8000..0x8000 + table.len()].copy_from_slice(&table);
    file.extend(app);
    file
}

fn app() -> Vec<u8> {
    firmware("the maker's", 0x2_0000)
}

fn padded(mut file: Vec<u8>, to: usize) -> Vec<u8> {
    file.resize(to, 0xFF);
    file
}

fn refusal(file: &[u8]) -> PackageRefusal {
    taken(file, FLASH).expect_err("a refusal")
}

#[test]
fn the_app_is_taken_unchanged_and_can_go_into_a_slot() {
    for file in [package(&app()), padded(package(&app()), 0x10_0000), padded(package(&app()), FLASH as usize)] {
        assert_eq!(taken(&file, FLASH).unwrap(), app());
    }
    assert!(Released::new(&profile(), Reader::as_sold().revisions(), taken(&package(&app()), FLASH).unwrap()).is_ok());
}

#[test]
fn it_may_lie_in_the_second_place_alone() {
    let mut file = padded(package(&[]), SECOND as usize);
    file.extend(app());
    assert_eq!(taken(&file, FLASH).unwrap(), app());
}

#[test]
fn an_app_alone_and_a_backup_are_no_package() {
    assert_eq!(refusal(&app()), PackageRefusal::App);
    let mut file = padded(package(&app()), FLASH as usize);
    file[0x9000] = 0;
    assert_eq!(refusal(&file), PackageRefusal::Backup);
    for flash in <[Vec<u8>; 2]>::from(installed([true, true], 0)) {
        backup(&flash);
        assert_eq!(refusal(&flash), PackageRefusal::Backup);
    }
}

#[test]
fn without_a_table_that_fits_nothing_is_taken() {
    let at = 0x8000;
    let changed = |change: &dyn Fn(&mut Vec<u8>)| {
        let mut file = package(&app());
        change(&mut file);
        refusal(&file)
    };
    assert_eq!(changed(&|f| f[at..at + 0xC00].fill(0xFF)), PackageRefusal::NoTable);
    assert_eq!(changed(&|f| f[at] = 0), PackageRefusal::NoTable);
    assert_eq!(changed(&|f| f[at + 12] ^= 1), PackageRefusal::NoTable); // a name, so only the checksum is wrong
    assert_eq!(changed(&|f| f.truncate(at + 0x100)), PackageRefusal::NoTable);
    assert_eq!(taken(&package(&app()), 8 << 20).unwrap_err(), PackageRefusal::NoTable); // for a larger flash
    for file in [vec![], vec![0x55; 0x9000]] {
        assert_eq!(refusal(&file), PackageRefusal::NoTable);
    }
}

#[test]
fn an_encrypted_app_is_refused_and_not_decrypted() {
    let hidden: Vec<u8> = app().iter().zip((0..=250).cycle()).map(|(a, b): (&u8, u8)| a ^ b ^ 0xA7).collect();
    assert_eq!(refusal(&package(&hidden)), PackageRefusal::Unreadable);
    // Also beside one that can be read: it is not known which one is meant.
    let mut file = padded(package(&app()), SECOND as usize);
    file.extend(hidden);
    assert_eq!(refusal(&file), PackageRefusal::Unreadable);
}

#[test]
fn an_empty_place_holds_no_firmware() {
    assert_eq!(refusal(&package(&[])), PackageRefusal::NoFirmware);
    assert_eq!(refusal(&package(&[0xFF; 0x1000])), PackageRefusal::NoFirmware);
}

#[test]
fn a_damaged_app_is_refused() {
    let whole = package(&app());
    let end = whole.len();
    for at in [APP + 40, APP + 0x1_0000, end - 1] {
        let mut file = whole.clone();
        file[at] ^= 1;
        assert_eq!(refusal(&file), PackageRefusal::Damaged, "{at:#x}");
    }
    for length in [APP + 40, end - 40, end - 1] {
        assert_eq!(refusal(&whole[..length]), PackageRefusal::Damaged, "{length:#x}");
    }
}

#[test]
fn an_app_without_a_hash_proves_nothing() {
    let mut bare = app();
    bare[23] = 0;
    seal(&mut bare);
    bare.truncate(bare.len() - 32);
    assert_eq!(refusal(&package(&bare)), PackageRefusal::NoHash);
}

#[test]
fn of_two_none_is_taken() {
    let [one, two] = images();
    let mut file = padded(package(&one), SECOND as usize);
    file.extend(two);
    assert_eq!(refusal(&file), PackageRefusal::Several(2));
    assert!(refusal(&file).to_string().contains("2 firmwares"));
}

#[test]
fn an_image_without_a_description_is_not_read_as_a_firmware() {
    assert_eq!(refusal(&package(&image(None, "x"))), PackageRefusal::Unreadable);
}
