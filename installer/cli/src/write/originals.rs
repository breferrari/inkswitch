//! The original loader and table, kept beside the backup from before inkswitch came to the reader. `remove` needs them.

use std::fs;
use std::io::{self, Write};

use inkswitch_core::backup::{Description, Hashes};

use crate::backup::Place;
use crate::files::{there, with_ending, write_whole};

/// Saves them with a description like that of a backup. An earlier run may have done it already. `false` if it was told why it cannot be.
pub(super) fn save(place: &Place, of: &Description, originals: &[u8], out: &mut dyn Write) -> io::Result<bool> {
    let saved = write(place, of, originals);
    if let Err(e) = &saved {
        writeln!(out, "The original loader and table cannot be saved beside the backup: {e}.")?;
    }
    Ok(saved.is_ok())
}

fn write(place: &Place, of: &Description, originals: &[u8]) -> io::Result<()> {
    let file = with_ending(&place.file, ".originals");
    let description = Description { hashes: Hashes::of(originals), ..of.clone() };
    let files = [(with_ending(&file, ".toml"), description.to_text().into_bytes()), (file, originals.to_vec())];
    for (path, bytes) in files {
        if !there(&path) {
            write_whole(&path, |file| file.write_all(&bytes))?;
        } else if fs::symlink_metadata(&path)?.is_symlink() || fs::read(&path)? != bytes {
            let name = path.display();
            return Err(io::Error::other(format!("{name} is there, and is not from this backup")));
        }
    }
    Ok(())
}
