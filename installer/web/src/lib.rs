//! The installer's rules as the page calls them. It hands over what `installer/core` decides, and adds no rule.

mod backup;
mod check;
mod data;
mod file;
mod lists;
mod overview;

pub use backup::Backup;
pub use check::{Check, Found, Question};
pub use data::{models, releases, Doubt, Firmware, Model};
pub use file::File;
pub use lists::{Lists, Offer, Whose};
pub use overview::{Holding, Overview, Place};
