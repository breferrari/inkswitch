//! What the owner reads during a removal.

use std::io::{self, Write};

use inkswitch_core::remove::{Held, Removal};
use inkswitch_core::steps::Part;
use inkswitch_core::Profile;

use super::Ready;
use crate::backup::Place;
use crate::write::words::{quoted, slot, still_in_download_mode, way_back};
use crate::Port;

fn firmware(held: &Held) -> String {
    match &held.name {
        Some(name) => format!("\"{name}\", in the {} slot,", slot(held.slot)),
        None => format!("The firmware in the {} slot", slot(held.slot)),
    }
}

/// What the owner reads before the yes.
pub(super) fn explain(
    removal: &Removal,
    begin: usize,
    port: &Port,
    profile: &Profile,
    place: &Place,
    out: &mut dyn Write,
) -> io::Result<()> {
    writeln!(out, "\nThis would take inkswitch off the reader:")?;
    writeln!(out, "  {} stays.", firmware(&removal.stays))?;
    if removal.stays.slot != 0 {
        writeln!(out, "  It moves to the first slot.")?;
    }
    if let Some(goes) = &removal.goes {
        writeln!(out, "  {} goes. After this it is only in the new backup.", firmware(goes))?;
    }
    if !removal.named {
        writeln!(out, "  The names that you gave could not be read, so these are what the firmwares call themselves.")?;
    }
    writeln!(out, "  The loader and the partition table from before the install come back.")?;
    writeln!(out, "  Settings, networks and the card stay as they are.")?;
    if begin > 0 {
        writeln!(out, "A removal was cut off here. This goes on where it stopped.")?;
        writeln!(out, "What was chosen in the boot menu since then does not count: the firmware named above stays.")?;
    }
    writeln!(out, "\nNobody has tried this on a reader yet. It ran in an emulator only.")?;
    writeln!(out, "Charge the reader, leave it on the cable, and keep this computer awake until the end.")?;
    writeln!(out, "If it is cut off, the same command goes on where it stopped.")?;
    writeln!(out, "If it is cut off while the loader or the table is written, the reader does not start.")?;
    writeln!(out, "Then, and whenever you want inkswitch and both firmwares back, this is the way:")?;
    back(port, profile, place, out)?;
    writeln!(out)
}

pub(super) fn go_on(part: Part, port: &Port, profile: &Profile, ready: &Ready, out: &mut dyn Write) -> io::Result<()> {
    still_in_download_mode(out)?;
    writeln!(out, "Do not reset it. Leave it on the cable, and run this again:")?;
    let path = |place: &Place| quoted(&place.file.to_string_lossy());
    writeln!(
        out,
        "  inkswitch remove --keep {} --backup {} --originals {}",
        ready.keep + 1,
        path(&ready.place),
        path(&ready.originals.0)
    )?;
    writeln!(out, "If you cannot do that now: it stays awake like this, and uses its battery.")?;
    if matches!(part, Part::Loader | Part::Table) {
        writeln!(out, "Reset does not help: it may not start before this was run again or the backup is back.")?;
    } else {
        writeln!(
            out,
            "Reset starts a firmware, or the boot menu. You can still run this again later, unless you choose"
        )?;
        writeln!(out, "another firmware in between. Then begin again, with a new name for the backup.")?;
    }
    writeln!(out, "If running it again does not help, this brings back the reader with inkswitch:")?;
    back(port, profile, &ready.place, out)
}

pub(super) fn done(removal: &Removal, place: &Place, out: &mut dyn Write) -> io::Result<()> {
    writeln!(out, "inkswitch is off the reader, and the chip has what was written.")?;
    if removal.goes.is_some() {
        writeln!(out, "The firmware that went is in {}. Keep it if you may want it again.", place.file.display())?;
    }
    Ok(())
}

fn back(port: &Port, profile: &Profile, place: &Place, out: &mut dyn Write) -> io::Result<()> {
    writeln!(out, "  inkswitch restore {}", quoted(&place.file.to_string_lossy()))?;
    writeln!(out, "Or without inkswitch:")?;
    way_back(port, std::iter::once(profile), place, out)
}
