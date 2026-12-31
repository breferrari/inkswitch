//! Readers whose firmwares are whole, so that install can plan with them.

use inkswitch_core::backup::{CheckedBackup, Description, Hashes};
use inkswitch_core::install::{plan, Built};
use inkswitch_core::steps::Write;
use sha2::{Digest, Sha256};

use super::{image, profile, table, Reader};

pub const FIRST: usize = 0x1_0000;
pub const SECOND: usize = 0x7F_0000;
pub const NEW_SECOND: usize = 0x7B_0000;
pub const OTADATA: usize = 0xE000;

/// An image whose bytes fit its hash, of about `length` bytes.
pub fn firmware(text: &str, length: usize) -> Vec<u8> {
    firmware_of("a_library", text, length)
}

/// One with these texts in its code.
pub fn holding(texts: &[&str]) -> Vec<u8> {
    let mut image = firmware("holding", 0x2_0000);
    for (at, text) in (0x4000..).step_by(0x100).zip(texts) {
        image[at..at + text.len()].copy_from_slice(text.as_bytes());
    }
    seal(&mut image);
    image
}

/// The same, of another project.
pub fn firmware_of(project: &str, text: &str, length: usize) -> Vec<u8> {
    let mut out = image(Some(project), text);
    out.truncate(24 + 8);
    let segment = length.next_multiple_of(4).max(256);
    out[28..32].copy_from_slice(&u32::try_from(segment).unwrap().to_le_bytes());
    out.extend(image(Some(project), text)[32..32 + 256].to_vec());
    out.resize(32 + segment, 0x11);
    out.resize(out.len() + 16 - out.len() % 16 + 32, 0);
    seal(&mut out);
    out
}

/// Gives an image the checksum and the hash that fit the rest of it.
pub fn seal(image: &mut [u8]) {
    let body = image.len() - 32;
    let (mut at, mut sum) = (24, 0xEF);
    for _ in 0..image[1] {
        let length = u32::from_le_bytes(image[at + 4..at + 8].try_into().unwrap()) as usize;
        sum = image[at + 8..at + 8 + length].iter().fold(sum, |sum, byte| sum ^ byte);
        at += 8 + length;
    }
    image[body - 1] = sum;
    let hash = Sha256::digest(&image[..body]);
    image[body..].copy_from_slice(&hash);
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
    build("reset", 20_000)
}

/// A build after that one: both parts are others, and longer or shorter than before.
pub fn newer() -> Built {
    build("newer", 23_000)
}

fn build(text: &str, length: usize) -> Built {
    let mut loader = firmware(&format!("[x] inkswitch loader: {text}"), length);
    let mut menu = image(Some("inkswitch_menu"), text);
    seal(&mut loader);
    seal(&mut menu);
    Built { loader, menu }
}

/// A menu app that says in the first line of its log for which model it was built.
pub fn menu_for(model: &str) -> Vec<u8> {
    let mut menu = firmware_of("inkswitch_menu", "a menu", 5000);
    let text = format!("inkswitch boot menu for the {model}\0");
    menu[0x400..0x400 + text.len()].copy_from_slice(text.as_bytes());
    seal(&mut menu);
    menu
}

pub fn described(flash: &[u8]) -> Description {
    let text = String::new;
    Description {
        model: profile().model,
        chip: profile().chip,
        revision: text(),
        mac: text(),
        date: text(),
        esptool: text(),
        hashes: Hashes::of(flash),
    }
}

pub fn backup(flash: &[u8]) -> CheckedBackup {
    CheckedBackup::new(&described(flash), flash.to_vec()).unwrap()
}

pub fn after(flash: &[u8], writes: &[Write]) -> Vec<u8> {
    let mut flash = flash.to_vec();
    writes.iter().for_each(|w| w.apply(&mut flash));
    flash
}

/// The slot that otadata names, told as ESP-IDF does.
pub fn named(flash: &[u8]) -> Option<u32> {
    let word = |at: usize| u32::from_le_bytes(flash[at..at + 4].try_into().unwrap());
    let counts = |at: &usize| {
        let (sequence, state) = (word(*at), word(at + 24));
        sequence != u32::MAX && state != 3 && state != 4 && flash[*at..at + 32] == entry(sequence, state)[..]
    };
    [OTADATA, OTADATA + 0x1000].iter().filter(|at| counts(at)).map(|at| word(*at)).max().map(|s| (s - 1) % 2)
}

/// What the record has to keep of otadata: the sequences of the updates that were undone.
pub fn undone(flash: &[u8]) -> [u32; 2] {
    let word = |at: usize| u32::from_le_bytes(flash[at..at + 4].try_into().unwrap());
    [OTADATA, OTADATA + 0x1000].map(|at| if [3, 4].contains(&word(at + 24)) { word(at) } else { u32::MAX })
}

/// The firmwares of [`installed`].
pub fn images() -> [Vec<u8>; 2] {
    // The first is longer than the second in one slot, and long enough to run through the second's shipped place.
    [firmware("one", 0x3_0000), firmware_of("b_library", "two", 9000)]
}

/// The flash of a reader as sold and after an install, with this slot chosen.
pub fn installed(slots: [bool; 2], chosen: u32) -> (Vec<u8>, Vec<u8>) {
    let images = images();
    let slot = |i: usize| slots[i].then_some(&images[i][..]);
    let reader = sold([slot(0), slot(1)], [Some((chosen + 3, u32::MAX)), None]);
    let names: Vec<String> = ["One", "Two"].iter().zip(slots).filter(|s| s.1).map(|s| s.0.to_string()).collect();
    let plan = plan(&profile(), &reader.check().0, &backup(&reader.flash), &built(), &names, "").unwrap();
    let flash = after(&reader.flash, plan.steps.writes("yes").unwrap());
    (reader.flash, flash)
}

/// The partitions of a package: its settings, and two places for a firmware.
const PACKED: [(u8, u8, u32, u32, &str); 4] = [
    (1, 2, 0x9000, 0x5000, "nvs"),
    (1, 0, 0xE000, 0x2000, "otadata"),
    (0, 0x10, 0x1_0000, 0x7E_0000, "app0"),
    (0, 0x11, 0x7F_0000, 0x7E_0000, "app1"),
];

/// A package with these bytes where the first firmware belongs. It ends with them, as a maker's does.
pub fn package(app: &[u8]) -> Vec<u8> {
    let mut file = firmware("a loader", 9000);
    file[32..36].fill(0); // a loader has no app description
    file.resize(FIRST, 0xFF);
    let table = table(&PACKED);
    file[0x8000..0x8000 + table.len()].copy_from_slice(&table);
    file.extend(app);
    file
}
