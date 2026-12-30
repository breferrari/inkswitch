//! What a chip answers without esptool between, against what esptool says of the same words.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use inkswitch_core::raw::{address, address_words, flash_id, revision_words, security_info};
use inkswitch_core::SecurityInfo;

#[test]
fn the_security_information_is_read_as_a_whole_or_not_at_all() {
    let mut answer = [0; 20];
    answer[..4].copy_from_slice(&5_u32.to_le_bytes());
    answer[4] = 7;
    answer[5..12].fill(0xEE); // the keys' purposes say nothing here
    answer[12] = 9;
    assert_eq!(security_info(&answer), Some(SecurityInfo { flags: 5, crypt_count: 7, chip_id: 9 }));
    for length in [0, 4, 12, 19] {
        assert_eq!(security_info(&answer[..length]), None, "{length}");
    }
    assert_eq!(security_info(&[0; 21]), None);
}

/// The answers are those of docs/proofs/p1-read-restore.md, from a reader, and of the emulator.
#[test]
fn the_flash_chip_is_named_as_esptool_names_it() {
    for (id, maker, device, size) in [
        (0x18_4020, 0x20, 0x4018, Some(16 << 20)),
        (0x18_609D, 0x9D, 0x6018, Some(16 << 20)),
        (0xFF_FFFF, 0xFF, 0xFFFF, None),
        (0, 0, 0, None),
    ] {
        let found = flash_id(id, [2 << 18, 0, 0]);
        assert_eq!((found.manufacturer, found.device, found.size()), (maker, device, size));
        assert_eq!(found.revision, "v0.2");
    }
}

#[test]
fn the_revision_is_put_together_from_its_parts() {
    let of = |words| flash_id(0, words).revision;
    assert_eq!(of([1 << 18, 0, 1]), "v0.1");
    assert_eq!(of([2 << 18, 0, 1]), "v0.2");
    assert_eq!(of([3 << 18, 1 << 23, 0]), "v0.11");
    assert_eq!(of([0, 1 << 24, 0]), "v1.0");
    // The first revision, whatever its major number says.
    assert_eq!(of([1 << 24, 3 << 24, 1]), "v0.0");
    assert_eq!(of([2 << 24, 3 << 24, 1]), "v3.0");
}

#[test]
fn no_word_with_the_readers_address_is_asked_for() {
    let words: Vec<u32> = revision_words(9).unwrap().iter().map(|w| w.address()).collect();
    assert_eq!(words, [0x6000_7050, 0x6000_7058, 0x6000_706C]);
    assert_eq!(revision_words(5), None);
}

/// The one exception, which only the description of a backup needs.
#[test]
fn the_address_has_words_of_its_own() {
    assert_eq!(address_words(9).unwrap().map(|w| w.address()), [0x6000_7044, 0x6000_7048]);
    assert_eq!(address_words(5), None);
    // Made up. What stands above the two bytes is no part of it.
    assert_eq!(address([0x0000_00AB, 0xFFFF_0200]), "02:00:00:00:00:ab");
}
