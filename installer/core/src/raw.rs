//! Reads what a chip answers to whoever talks to it without esptool. With esptool, that tool reads it, and
//! `docs/proofs` and the tests hold the two to the same reader.

use crate::chip::{FlashId, FuseRegister, SecurityInfo, CHIPS};

/// The answer to the ROM's question for its security information: flags, the counter of flash encryption, the purposes of
/// seven keys, the chip's number and a version. As in esptool 5.7, `loader.py`, `get_security_info`.
#[must_use]
pub fn security_info(answer: &[u8]) -> Option<SecurityInfo> {
    let word = |at: usize| answer.get(at..at + 4)?.try_into().ok().map(u32::from_le_bytes);
    // An older chip answers with 12 bytes and does not say its number.
    let whole = answer.len() == 20;
    whole.then_some(SecurityInfo { flags: word(0)?, crypt_count: *answer.get(4)?, chip_id: word(12)? })
}

/// The fuse words that hold the revision of the chip with this number, in the order that [`flash_id`] wants them.
#[must_use]
pub fn revision_words(chip_id: u32) -> Option<[FuseRegister; 3]> {
    let words = &CHIPS.iter().find(|c| u32::from(c.id) == chip_id)?.revisions;
    Some([words.minor, words.high, words.major])
}

/// The fuse words that hold the reader's address, in the order that [`address`] wants them. For the description of a backup alone.
#[must_use]
pub fn address_words(chip_id: u32) -> Option<[FuseRegister; 2]> {
    Some(CHIPS.iter().find(|c| u32::from(c.id) == chip_id)?.address)
}

/// The address as every description has it, so that a capital letter is never another reader. As in esptool 5.7,
/// `targets/esp32s3.py`, `read_mac`.
#[must_use]
pub fn address([low, high]: [u32; 2]) -> String {
    let [.., a, b] = high.to_be_bytes();
    let [c, d, e, f] = low.to_be_bytes();
    [a, b, c, d, e, f].map(|byte| format!("{byte:02x}")).join(":")
}

/// `id` is the answer of the flash chip as its controller holds it: the maker in the lowest byte, and then the two bytes
/// of the device. `words` are those of [`revision_words`].
#[must_use]
pub fn flash_id(id: u32, words: [u32; 3]) -> FlashId {
    let [maker, high, low, _] = id.to_le_bytes();
    FlashId { manufacturer: maker, device: u16::from_be_bytes([high, low]), revision: revision(words) }
}

/// As in esptool 5.7, `targets/esp32s3.py`.
fn revision([low, high, block]: [u32; 3]) -> String {
    let minor = (((high >> 23) & 1) << 3) + ((low >> 18) & 0b111);
    // The first revision used the place of the major number for something else. It is told by its fuse block, v1.1.
    let first = minor & 0b111 == 0 && block & 0b11 == 1 && (low >> 24) & 0b111 == 1;
    if first {
        "v0.0".to_owned()
    } else {
        format!("v{}.{minor}", (high >> 24) & 0b11)
    }
}
