//! Readers whose firmwares are whole, so that install can plan with them.

use inkswitch_core::install::Built;
use sha2::{Digest, Sha256};

use super::{image, Reader};

pub const FIRST: usize = 0x1_0000;
pub const SECOND: usize = 0x7F_0000;
pub const NEW_SECOND: usize = 0x7D_0000;
pub const OTADATA: usize = 0xE000;

/// An image whose bytes fit its hash, of about `length` bytes.
pub fn firmware(text: &str, length: usize) -> Vec<u8> {
    let mut out = image(Some("a_library"), text);
    out.truncate(24 + 8);
    let segment = length.next_multiple_of(4).max(256);
    out[28..32].copy_from_slice(&u32::try_from(segment).unwrap().to_le_bytes());
    out.extend(image(Some("a_library"), text)[32..32 + 256].to_vec());
    out.resize(32 + segment, 0x11);
    out.resize(out.len() + 16 - out.len() % 16, 0);
    let hash = Sha256::digest(&out);
    out.extend(hash);
    out
}

pub fn entry(sequence: u32, state: u32) -> Vec<u8> {
    // CRC-32 with the initial value 0, one bit at a time: not the code under test.
    let mut crc = 0u32;
    for bit in (0..32).map(|i| sequence >> i & 1) {
        crc = if (crc ^ bit) & 1 == 1 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
    }
    let mut out = sequence.to_le_bytes().to_vec();
    out.resize(24, 0xFF);
    out.extend(state.to_le_bytes());
    out.extend((!crc).to_le_bytes());
    out
}

/// A reader as sold, with these images in its slots and these two entries of otadata.
pub fn sold(slots: [Option<&[u8]>; 2], entries: [Option<(u32, u32)>; 2]) -> Reader {
    let mut reader = Reader::as_sold();
    reader.flash[0x9000..].fill(0xFF);
    reader.flash[0x9000..0xE000].fill(0xA1); // nvs, which has to stay as it is
    reader.flash[0xFD_0000..].fill(0xA2); // littlefs and coredump
    for (at, image) in [FIRST, SECOND].into_iter().zip(slots) {
        reader.put(at, image.unwrap_or_default());
    }
    for (at, e) in [OTADATA, OTADATA + 0x1000].into_iter().zip(entries) {
        reader.put(at, &e.map(|(sequence, state)| entry(sequence, state)).unwrap_or_default());
    }
    reader
}

pub fn built() -> Built {
    let mut loader = firmware("[x] inkswitch loader: reset", 20_000);
    let mut menu = image(Some("inkswitch_menu"), "");
    for image in [&mut loader, &mut menu] {
        let body = image.len() - 32;
        let hash = Sha256::digest(&image[..body]);
        image[body..].copy_from_slice(&hash);
    }
    Built { loader, menu }
}
