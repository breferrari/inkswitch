//! The installer's rules as the page calls them. It hands over what `installer/core` decides, and adds no rule.

mod data;

pub use data::{models, releases, Firmware, Model, Question};
