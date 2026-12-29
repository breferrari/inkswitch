//! The two files of a build of inkswitch, for the commands that write them.

use std::fs;
use std::io::{self, Write};
use std::path::Path;

use inkswitch_core::install::Built;

/// The names that the two builds give their files.
const FILES: [&str; 2] = ["bootloader.bin", "inkswitch_menu.bin"];

/// Reads both from the folder. `None` if it was told which one cannot be read.
pub(super) fn read(folder: &str, out: &mut dyn Write) -> io::Result<Option<Built>> {
    let mut images = Vec::new();
    for name in FILES {
        let path = Path::new(folder).join(name);
        match fs::read(&path) {
            Ok(image) => images.push(image),
            Err(e) => {
                writeln!(out, "{} of the build cannot be read ({e}).", path.display())?;
                return Ok(None);
            }
        }
    }
    let [loader, menu] = <[Vec<u8>; 2]>::try_from(images).unwrap_or_default();
    Ok(Some(Built { loader, menu }))
}
