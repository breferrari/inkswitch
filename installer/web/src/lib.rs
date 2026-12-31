//! The installer's rules as the page calls them. It hands over what `installer/core` decides, and adds no rule.

mod backup;
mod check;
mod choices;
mod data;
mod file;
mod lists;
mod overview;
mod owner;
mod plan;
mod restored;
mod sets;
#[cfg(feature = "untried")]
mod work;

pub use backup::Backup;
pub use check::{Check, Found, Question};
pub use choices::{name_fault, names, Choices};
pub use data::{models, releases, Doubt, Firmware, Model};
pub use file::File;
pub use lists::{Lists, Offer, Whose};
pub use overview::{Holding, Overview, Place};
pub use owner::Owner;
pub use plan::Plan;
pub use restored::Restored;
pub use sets::{After, Cut, Sets, Sharing};
#[cfg(feature = "untried")]
pub use work::{Next, Work};
