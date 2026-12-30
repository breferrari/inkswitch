//! The installer's rules as the page calls them. It hands over what `installer/core` decides, and adds no rule.

mod check;
mod data;
mod lists;

pub use check::{Check, Found, Question, Slot};
pub use data::{models, releases, Doubt, Firmware, Model};
pub use lists::Lists;
