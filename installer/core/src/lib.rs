//! The installer's rules.
//!
//! This crate decides and never acts: it has no access to a serial port, a file or the network,
//! so that the command line and a web page can share it. It also builds for `wasm32-unknown-unknown`.

mod crc;

pub use crc::crc32;
