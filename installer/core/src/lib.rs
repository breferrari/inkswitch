//! The installer's rules.
//!
//! This crate decides and never acts: it has no access to a serial port, a file or the network,
//! so that the command line and a web page can share it. It also builds for `wasm32-unknown-unknown`.
//!
//! [`check`] is given what a reader has answered so far. It returns the next question, or the report.

pub mod add;
mod answers;
pub mod apart;
/// A backup on the computer, and the description beside it.
pub mod backup;
mod bytes;
pub mod card;
mod check;
mod chip;
mod crc;
mod held;
/// App images, as ESP-IDF lays them out.
pub mod image;
/// The list of writes that installs inkswitch.
pub mod install;
pub mod kept;
pub mod lead;
pub mod left;
mod list;
mod locks;
/// The readers that an owner can pick from.
pub mod marks;
pub mod models;
pub mod names;
mod otadata;
pub mod overview;
pub mod package;
pub mod picked;
mod profile;
pub mod raw;
/// inkswitch's record, as `common/include/isw_record.h` defines it.
pub mod record;
/// The firmwares that are known by name.
pub mod releases;
pub mod remove;
mod report;
pub mod restore;
mod revisions;
mod settings;
pub mod setup;
pub mod shape;
/// What two firmwares do to each other's settings.
pub mod shared;
pub mod steps;
/// Partition tables, as ESP-IDF writes them.
pub mod table;
/// What is known of a firmware before it is written.
pub mod tried;
pub mod update;

pub use answers::Answers;
pub use check::{check, inside, Step};
pub use chip::{FlashId, FlashRange, FuseRegister, Operation, SecurityInfo};
pub use crc::crc32;
pub use profile::{Profile, ProfileError, UsbId};
pub use report::{Inkswitch, Layout, Loader, Lock, Missing, Note, Refusal, Report, Slot};
pub use revisions::Revisions;
