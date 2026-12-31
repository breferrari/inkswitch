//! The installer's rules as the page calls them. It hands over what `installer/core` decides, and adds no rule.

#[cfg(feature = "untried")]
mod again;
#[cfg(feature = "untried")]
mod asking;
mod backup;
mod check;
mod choices;
mod data;
mod file;
mod lists;
mod overview;
mod plan;
mod restored;
mod sets;
#[cfg(feature = "untried")]
mod work;

#[cfg(feature = "untried")]
pub use again::{Again, Naming};
#[cfg(feature = "untried")]
pub use asking::Next;
pub use backup::Backup;
pub use check::{Check, Found, Question};
pub use choices::Choices;
pub use data::{models, releases, Doubt, Firmware, Model};
pub use file::File;
pub use lists::{Lists, Offer, Whose};
pub use overview::{Holding, Overview, Place};
pub use plan::Plan;
pub use restored::Restored;
pub use sets::{After, Cut, Sets, Sharing};
#[cfg(feature = "untried")]
pub use work::Work;
