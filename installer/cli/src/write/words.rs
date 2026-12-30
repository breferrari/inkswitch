//! What the commands that write have in common of what the owner reads.

use std::io::{self, BufRead, Write};

use inkswitch_core::apart::{Keeps, Pair};
use inkswitch_core::lead::Place as At;
use inkswitch_core::remove::Held;
use inkswitch_core::steps::Part;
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

/// The slots as the owner reads them.
pub(super) fn slot(number: u8) -> &'static str {
    if number == 0 {
        "first"
    } else {
        "second"
    }
}

pub(super) fn what(part: Part) -> String {
    match part {
        Part::Firmware(to) => format!("a firmware into the {} slot", slot(to)),
        Part::Choice(to) => format!("the entry that starts the {} slot", slot(to)),
        Part::Menu => "the menu app".to_owned(),
        Part::Record => "the names".to_owned(),
        Part::Loader => "the loader".to_owned(),
        Part::Table => "the partition table".to_owned(),
        Part::Old => "the place of the second slot, emptied".to_owned(),
        Part::Rest => "the places of the menu app and the names, emptied".to_owned(),
    }
}

/// The step that the work is at. A whole backup has two: the write, and the comparison after it.
pub(super) fn step(at: &At, writes: bool) -> String {
    match at.part {
        Some(part) => format!("{} of {}, {}", at.number, at.of, what(part)),
        None if writes => "Writing the whole flash.".to_owned(),
        None => "Comparing it with the backup.".to_owned(),
    }
}

/// For the beginning of a sentence.
pub(super) fn capital(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map(|c| c.to_ascii_uppercase()).into_iter().chain(chars).collect()
}

/// After a write that failed.
pub(super) fn still_in_download_mode(out: &mut dyn Write) -> io::Result<()> {
    writeln!(out, "The reader should be in download mode still, with a screen that stands still.")?;
    writeln!(out, "If it changes or reacts to keys, a firmware has started. Then put it into download mode by hand,")?;
    writeln!(out, "as below, before you go on.")
}

/// A firmware by its name and its place, for a sentence that goes on.
pub(super) fn firmware(held: &Held) -> String {
    match &held.name {
        Some(name) => format!("\"{name}\", in the {} slot,", slot(held.slot)),
        None => format!("The firmware in the {} slot", slot(held.slot)),
    }
}

/// Of a new firmware without a hash.
pub(super) fn no_hash(out: &mut dyn Write) -> io::Result<()> {
    writeln!(
        out,
        "  The file carries no hash, only a checksum of one byte. That does not show every damage on its way."
    )
}

/// What two firmwares on one reader do to each other.
pub(super) fn same_places(out: &mut dyn Write) -> io::Result<()> {
    writeln!(
        out,
        "Both firmwares keep what they save in the same places, on the reader and on the card. One may change"
    )?;
    writeln!(
        out,
        "what the other saved, such as passwords, settings or your page in a book. The books themselves stay."
    )
}

/// That neither firmware writes over the other one from now on, and what that costs. `two` has the names.
pub(super) fn kept_apart(two: [(&str, Keeps); 2], out: &mut dyn Write) -> io::Result<()> {
    writeln!(out, "  Both slots are marked as read-only, so that no firmware puts its own update over the other one.")?;
    writeln!(out, "  A firmware refuses its own updates then. To update one, use inkswitch add with the new file.")?;
    writeln!(out, "  That was tried on an emulated reader, and not on a real one yet.")?;
    for (name, keeps) in two {
        match keeps {
            Keeps::Yes => {}
            Keeps::No => writeln!(
                out,
                "  \"{name}\" is built with an ESP-IDF that does not know the mark: its update may still replace the other one."
            )?,
            Keeps::Unknown => {
                writeln!(out, "  inkswitch cannot tell whether \"{name}\" keeps to the mark. Do not update it by itself.")?;
            }
        }
    }
    Ok(())
}

/// What the owner cannot see of how the two slots were judged: that they stay open, or that they are marked for want of a name.
pub(super) fn judged(pair: Option<&Pair>, out: &mut dyn Write) -> io::Result<()> {
    match pair {
        Some(Pair::One(name)) => {
            writeln!(
                out,
                "  Both slots have a version of the same firmware, {}, by what the images say.",
                quoted(name)
            )?;
            writeln!(out, "  So they are not marked as read-only, and it goes on updating itself into the other slot.")
        }
        Some(Pair::Unsaid) => {
            writeln!(
                out,
                "  inkswitch cannot tell whether the two are one firmware in two versions. It takes them for two."
            )
        }
        Some(Pair::Two) | None => Ok(()),
    }
}

/// After a cut in the partition table, of a list that has it last.
pub(super) fn cut_in_the_table(out: &mut dyn Write) -> io::Result<()> {
    writeln!(out, "If it is cut off in the last step, the partition table, the reader starts no firmware.")?;
    writeln!(out, "Then it needs USB: the same command mends it.")
}

/// The two ways back to a backup that a command made itself.
pub(super) fn back(port: &Port, profile: &Profile, place: &Place, out: &mut dyn Write) -> io::Result<()> {
    writeln!(out, "  inkswitch restore {}", quoted(&place.file.to_string_lossy()))?;
    writeln!(out, "Or without inkswitch:")?;
    way_back(port, std::iter::once(profile), place, out)
}

/// Asks for the name of the firmware that `what` tells of. Nothing typed takes the suggestion.
pub(super) fn ask_name(
    what: &str,
    suggested: Option<&str>,
    input: &mut dyn BufRead,
    out: &mut dyn Write,
) -> io::Result<String> {
    write!(out, "A name for {what}, as the boot menu will show it")?;
    if let Some(name) = suggested {
        write!(out, ". Enter alone takes \"{name}\"")?;
    }
    write!(out, ": ")?;
    out.flush()?;
    let mut typed = String::new();
    input.read_line(&mut typed)?;
    writeln!(out)?;
    // The end of the input is no Enter, and takes nothing by itself: the yes will be missing too.
    let typed = typed.trim();
    Ok(if typed.is_empty() { suggested.unwrap_or_default().to_owned() } else { typed.to_owned() })
}
