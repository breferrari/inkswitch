use crate::revisions::Words;

/// Everything that may be asked of a reader to look at it. None of it can write.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Operation {
    /// The security flags, the encryption counter and the chip's number.
    SecurityInfo,
    /// The flash chip's id, and the chip's revision.
    FlashId,
    /// One word of the fuses.
    ReadFuse(FuseRegister),
    /// A range of the flash.
    ReadFlash(FlashRange),
}

/// The address of a fuse word that may be read. Only this crate can make one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct FuseRegister(u32);

impl FuseRegister {
    /// Where the word is in the chip's memory.
    #[must_use]
    pub fn address(self) -> u32 {
        self.0
    }
}

/// A range that lies inside the flash.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct FlashRange {
    offset: u32,
    length: u32,
}

impl FlashRange {
    /// `None` if the range is empty or leaves the flash.
    #[must_use]
    pub fn new(offset: u32, length: u32, flash_size: u32) -> Option<Self> {
        let inside = length > 0 && offset <= flash_size && length <= flash_size - offset;
        inside.then_some(Self { offset, length })
    }

    /// Where it begins.
    #[must_use]
    pub fn offset(self) -> u32 {
        self.offset
    }

    /// Its length in bytes.
    #[must_use]
    pub fn length(self) -> u32 {
        self.length
    }
}

/// What the chip's ROM says about its locks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SecurityInfo {
    /// One bit for each setting.
    pub flags: u32,
    /// The fuse bits that count flash encryption.
    pub crypt_count: u8,
    /// The chip, as image headers number them too.
    pub chip_id: u32,
}

/// What the flash chip says of itself, and the revision of the main chip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlashId {
    /// Who made the flash chip.
    pub manufacturer: u8,
    /// Its type, and in the last byte its size.
    pub device: u16,
    /// Of the main chip, such as `v0.2`.
    pub revision: String,
}

impl FlashId {
    /// The last byte of the id is the size as a power of two. That is a convention of flash chips and no rule.
    #[must_use]
    pub fn size(&self) -> Option<u32> {
        let power = self.device & 0xFF;
        (20..=27).contains(&power).then(|| 1 << power)
    }
}

/// A chip whose fuses this crate knows.
pub(crate) struct Chip {
    pub(crate) id: u16,
    pub(crate) name: &'static str,
    pub(crate) write_protect: FuseRegister,
    /// Words 1 to 4 of block 0.
    pub(crate) data: [FuseRegister; 4],
    pub(crate) revisions: Words,
    /// The four lower bytes of the MAC address, and the two above them.
    pub(crate) address: [FuseRegister; 2],
}

/// The words are block 0 as it is read back. Addresses: esptool 5.7, `targets/esp32s3.py`. Bits, in `locks.rs`:
/// `espefuse/efuse_defs/esp32s3.yaml`, where word 0 is `WR_DIS` at 0x6000702C and words 1 to 4 are `data` here.
/// The words with the revisions are named in ESP-IDF v5.5.5, `soc/esp32s3/register/soc/efuse_reg.h`: `RD_REPEAT_DATA4`,
/// `RD_MAC_SPI_SYS_3`, `RD_MAC_SPI_SYS_5` and `RD_SYS_PART1_DATA4`. `address` holds the MAC
/// address, by which networks know a reader. It is read for the description of a backup, and for nothing else. Never read: the
/// optional unique id, from 0x6000705C to 0x60007068, and the keys behind them.
pub(crate) const CHIPS: [Chip; 1] = [Chip {
    id: 9,
    name: "ESP32-S3",
    write_protect: FuseRegister(0x6000_702C),
    data: [FuseRegister(0x6000_7030), FuseRegister(0x6000_7034), FuseRegister(0x6000_7038), FuseRegister(0x6000_703C)],
    revisions: Words {
        lifted: FuseRegister(0x6000_7040),
        minor: FuseRegister(0x6000_7050),
        high: FuseRegister(0x6000_7058),
        major: FuseRegister(0x6000_706C),
    },
    address: [FuseRegister(0x6000_7044), FuseRegister(0x6000_7048)],
}];

/// The number that an image for this chip carries. `None` for a chip that this crate does not know. Then no
/// firmware is whole, so whoever asks for that has checked the chip before.
pub(crate) fn id_of(name: &str) -> Option<u16> {
    CHIPS.iter().find(|c| c.name == name).map(|c| c.id)
}
