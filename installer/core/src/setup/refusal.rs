use std::fmt;

use crate::add::AddRefusal;
use crate::install::InstallRefusal;
use crate::overview::Update;

/// Why there is no plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SetupRefusal {
    /// What an install refuses too.
    Install(InstallRefusal),
    /// What an addition refuses too.
    Add(AddRefusal),
    /// The firmware in the other slot has to start while this slot, 0 or 1, is written, and there is none.
    NothingElse(u8),
    /// The slot, 0 or 1, that is to start holds nothing.
    NothingToStart(u8),
    /// The update in this slot, 0 or 1, was undone. No loader starts it, so it cannot be kept, and nothing can rest on it.
    Undone(u8),
    /// The firmware for this slot, or in it, was tried after the boot menu and not seen to work.
    NotSeenToWork {
        /// The slot, 0 or 1.
        slot: u8,
        /// Whether it is the very file that was tried. Else it calls itself by the same name and version.
        is_that_file: bool,
        /// Its version.
        version: String,
        /// What was seen, and the way there is.
        way: String,
    },
    /// The firmware in this slot, 0 or 1, does not say its name. The owner has to give one.
    NoName(u8),
    /// Both firmwares are new, and nobody named one to start.
    NoStart,
    /// Only some of inkswitch is on the reader, and this is no run that goes on.
    Partly,
    /// Both would have the same name.
    SameName,
}

impl From<InstallRefusal> for SetupRefusal {
    fn from(why: InstallRefusal) -> Self {
        if let InstallRefusal::NothingElse(slot) = why {
            Self::NothingElse(slot)
        } else {
            Self::Install(why)
        }
    }
}

impl From<AddRefusal> for SetupRefusal {
    fn from(why: AddRefusal) -> Self {
        Self::Add(why)
    }
}

impl fmt::Display for SetupRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let place = |slot: &u8| if *slot == 0 { "first" } else { "second" };
        match self {
            Self::Install(why) => why.fmt(f),
            Self::Add(why) => why.fmt(f),
            Self::NothingElse(slot) => write!(
                f,
                "nothing else would start while the {} slot is written. Put the new firmware into the {} slot, and keep \
                 the one that is there",
                place(slot),
                place(&u8::from(*slot == 0))
            ),
            Self::NothingToStart(slot) => write!(f, "the {} slot is to start and would hold no firmware", place(slot)),
            Self::Undone(slot) => {
                write!(f, "{}. It cannot be kept. Choose a firmware for that slot", Update::Undone.says(*slot))
            }
            Self::NotSeenToWork { slot, is_that_file, version, way } => {
                let it = if *is_that_file { "the firmware" } else { "a firmware that calls itself like the one" };
                write!(f, "{it} {version} in the {} slot was not seen to work with the boot menu. {way}", place(slot))
            }
            Self::NoName(slot) => write!(f, "the firmware in the {} slot does not say its name. Give it one", place(slot)),
            Self::NoStart => f.write_str("both firmwares are new, and none was named to start. Say which one"),
            Self::Partly => f.write_str(
                "inkswitch is only partly on this reader. Run the command that was cut off again, with the same backup, or \
                 restore that backup",
            ),
            Self::SameName => f.write_str("both firmwares have the same name. Choose another for one of them"),
        }
    }
}

impl std::error::Error for SetupRefusal {}
