use std::fmt;

use crate::chip::FuseRegister;
use crate::image::Content;
use crate::table::Fault;

/// What was found, and every reason not to write to this reader.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Report {
    /// The model whose profile fits.
    pub model: Option<String>,
    /// The chip, if a profile has it.
    pub chip: Option<String>,
    /// Which of the profile's two tables the reader has.
    pub layout: Option<Layout>,
    /// Whether inkswitch's table marks both slots as read-only. `None` with another table.
    pub apart: Option<bool>,
    /// Whose loader is at the beginning of the flash.
    pub loader: Option<Loader>,
    /// The slots for a firmware, in the order of the table.
    pub slots: Vec<Slot>,
    /// Whether inkswitch is there, once that can be told.
    pub inkswitch: Option<Inkswitch>,
    /// What the owner should know, and what is no reason to refuse.
    pub notes: Vec<Note>,
    /// With one of these, nothing may be written.
    pub refusals: Vec<Refusal>,
}

/// Which table the reader has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    /// The one the model is sold with.
    Shipped,
    /// The one inkswitch writes.
    Installed,
}

/// Whose loader it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Loader {
    /// inkswitch's.
    Ours,
    /// The one the model is sold with.
    Shipped,
    /// A loader of somebody else, or one whose hash the profile does not have.
    Unknown,
    /// No whole loader.
    Broken,
}

/// One slot for a firmware.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slot {
    /// Its name in the table.
    pub label: String,
    /// Where it begins in the flash.
    pub offset: u32,
    /// What is in it.
    pub content: Content,
}

/// Whether inkswitch is on the reader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inkswitch {
    /// Nothing of it.
    Absent,
    /// All of it.
    Whole,
    /// Some of it. An install that was cut off looks like this.
    Partial(Vec<Missing>),
}

/// A part of inkswitch that is not there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Missing {
    /// The loader.
    Loader,
    /// The table.
    Table,
    /// The menu app.
    Menu,
}

/// What is no reason to refuse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Note {
    /// Some fuses cannot be changed any more.
    FusesWriteProtected(u32),
    /// Download mode cannot be forced from the computer. Inferred from the fuse's description: only the buttons lead there.
    ForcedDownloadOff,
    /// The chip's other USB device is off. The installer does not use it.
    UsbOtgOff,
    /// The profile was not seen with this revision of the chip.
    NewRevision(String),
    /// Both sectors of the record hold something that is no record.
    RecordDamaged,
    /// A later version of inkswitch wrote the record.
    RecordLater,
    /// The slot's image is for another chip.
    OtherChip(String),
}

/// A lock that was set on the reader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lock {
    /// Only signed loaders start.
    SecureBoot,
    /// The flash is encrypted, or was.
    FlashEncryption,
    /// Download mode answers next to nothing.
    SecureDownload,
    /// There is no download mode.
    DownloadModeOff,
    /// The USB device is off.
    UsbOff,
    /// Download mode does not listen on USB.
    UsbDownloadOff,
    /// Another security setting, with the flags that are set.
    Other(u32),
}

/// A reason not to write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The port is there, and nothing answers in download mode.
    NoAnswer,
    /// The security information cannot be read.
    SecurityUnreadable,
    /// The flash chip does not say what it is.
    FlashIdUnreadable,
    /// A fuse word cannot be read.
    FuseUnreadable(FuseRegister),
    /// A part of the flash cannot be read.
    FlashUnreadable,
    /// No profile has this chip. Its number is given.
    UnknownChip(u32),
    /// No profile for this chip has a flash with this id.
    UnknownFlash(u8, u16),
    /// The table has a fault.
    TableFault(Fault),
    /// The table's MD5 is wrong, or it has none.
    TableChecksum,
    /// The table is neither the shipped nor the installed one of a profile.
    UnknownTable,
    /// The same, and the loader is inkswitch's: another build wrote them.
    OtherInkswitch,
    /// A lock is set.
    Locked(Lock),
}

impl Refusal {
    /// Whether it is about the partition table alone. Writing a backup back takes such a reason away.
    #[must_use]
    pub const fn is_of_the_table(&self) -> bool {
        matches!(self, Self::TableFault(_) | Self::TableChecksum | Self::UnknownTable | Self::OtherInkswitch)
    }
}

impl fmt::Display for Lock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SecureBoot => f.write_str("secure boot is on"),
            Self::FlashEncryption => f.write_str("flash encryption is on, or was"),
            Self::SecureDownload => f.write_str("secure download mode is on"),
            Self::DownloadModeOff => f.write_str("download mode is off"),
            Self::UsbOff => f.write_str("USB is off"),
            Self::UsbDownloadOff => f.write_str("download mode over USB is off"),
            Self::Other(flags) => write!(f, "another security setting is on (flags {flags:#010x})"),
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoAnswer => f.write_str("the reader does not answer in download mode"),
            Self::SecurityUnreadable => {
                f.write_str("the security information cannot be read, so a lock cannot be ruled out")
            }
            Self::FlashIdUnreadable => f.write_str("the flash chip's id cannot be read"),
            Self::FuseUnreadable(r) => {
                write!(f, "the fuse word at {:#010x} cannot be read, so a lock cannot be ruled out", r.address())
            }
            Self::FlashUnreadable => f.write_str("a part of the flash cannot be read"),
            Self::UnknownChip(id) => write!(f, "no profile has this chip (number {id})"),
            Self::UnknownFlash(maker, device) => {
                write!(f, "no profile has a flash of this size (id {maker:02x} {device:04x})")
            }
            Self::TableFault(fault) => f.write_str(match fault {
                Fault::Empty => "there is no partition table",
                Fault::Damaged => "the partition table is damaged",
                Fault::Outside => "the partition table has a partition outside the flash",
                Fault::Overlap => "the partition table has partitions that overlap",
            }),
            Self::TableChecksum => f.write_str("the partition table's check value is wrong or missing"),
            Self::UnknownTable => f.write_str("no profile has this partition table"),
            Self::OtherInkswitch => f.write_str(
                "another build of inkswitch is on it, whose partition table this one does not know. To go on, restore the backup from before that install, then install again",
            ),
            Self::Locked(lock) => write!(f, "the reader is locked: {lock}"),
        }
    }
}

impl fmt::Display for Missing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Loader => "the loader",
            Self::Table => "the partition table",
            Self::Menu => "the menu app",
        })
    }
}

impl fmt::Display for Note {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FusesWriteProtected(bits) => {
                write!(f, "some fuses of this reader are write-protected ({bits:#010x}). That locks nothing here.")
            }
            Self::ForcedDownloadOff => f.write_str(
                "a computer may not be able to start this reader's download mode. Its buttons may be needed.",
            ),
            Self::UsbOtgOff => f.write_str("one of the chip's two USB devices is off. inkswitch does not use it."),
            Self::NewRevision(r) => write!(f, "no reader with chip revision {r} was seen before."),
            Self::RecordDamaged => f.write_str("inkswitch's record of the chosen firmware is damaged."),
            Self::RecordLater => f.write_str("a later version of inkswitch wrote the record of the choice."),
            Self::OtherChip(slot) => write!(f, "the firmware in {slot} is for another chip."),
        }
    }
}
