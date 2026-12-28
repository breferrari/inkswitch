//! What the commands that write have in common of what the owner reads.

use std::io::{self, Write};

use inkswitch_core::Profile;

use crate::backup::Place;
use crate::esptool::KEEP;
use crate::{say, Port};

/// For a shell, whatever is in it.
pub(super) fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

/// The command that was tried on a reader, in docs/proofs/p1-read-restore.md.
pub(super) fn way_back<'a>(
    port: &Port,
    profiles: impl Iterator<Item = &'a Profile>,
    place: &Place,
    out: &mut dyn Write,
) -> io::Result<()> {
    let (keep, file) = (KEEP.join(" "), quoted(&place.file.to_string_lossy()));
    writeln!(out, "  esptool --port {} write-flash {keep} 0 {file}", quoted(&port.name))?;
    say::download_mode(profiles, out)
}

/// After a write that failed.
pub(super) fn still_in_download_mode(out: &mut dyn Write) -> io::Result<()> {
    writeln!(out, "The reader should be in download mode still, with a screen that stands still.")?;
    writeln!(out, "If it changes or reacts to keys, a firmware has started. Then put it into download mode by hand,")?;
    writeln!(out, "as below, before you go on.")
}
