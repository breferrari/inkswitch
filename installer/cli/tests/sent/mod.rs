//! A reader in memory that answers the questions of the page as a chip does.
#![allow(dead_code, clippy::unwrap_used, clippy::panic)]

use inkswitch_web::Question;

use crate::support::{Reader, FUSES};

pub fn made(mut reader: Reader, change: impl Fn(&mut Reader)) -> Reader {
    // The revision that the stand-in for esptool names, v0.2, is in the lower part of this word.
    reader.fuses[6] = Some(2 << 24 | 2 << 18);
    change(&mut reader);
    reader
}

/// Where a chip has the address of the reader. Only a backup asks there.
pub const ADDRESS: [u32; 2] = [0x6000_7044, 0x6000_7048];

/// What a chip sends for a question.
pub fn sent(reader: &Reader, asked: &Question) -> Option<Vec<u8>> {
    let from = asked.offset as usize;
    match asked.kind.as_str() {
        "security" => {
            let info = reader.security?;
            let mut all = info.flags.to_le_bytes().to_vec();
            all.extend([info.crypt_count, 0, 0, 0, 0, 0, 0, 12]);
            all.extend(info.chip_id.to_le_bytes());
            all.extend([0; 4]);
            Some(all)
        }
        "flash-id" => reader.flash_id.as_ref().map(|id| {
            let [high, low] = id.device.to_be_bytes();
            vec![id.manufacturer, high, low]
        }),
        // Made up.
        "word" if asked.offset == ADDRESS[0] => Some(0xAB_u32.to_le_bytes().to_vec()),
        "word" if asked.offset == ADDRESS[1] => Some(0x0200_u32.to_le_bytes().to_vec()),
        "word" => {
            let word = FUSES.iter().position(|f| *f == asked.offset).map_or(Some(0), |i| reader.fuses[i]);
            word.map(|w| w.to_le_bytes().to_vec())
        }
        "flash" => {
            let to = from + asked.length as usize;
            assert!(to <= 0x9000 || from >= 0xE000, "it asks for the owner's settings");
            (to <= reader.readable).then(|| reader.flash[from..to].to_vec())
        }
        other => panic!("{other}"),
    }
}
