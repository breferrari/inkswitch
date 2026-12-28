//! What the owner reads during an addition.

use std::io::{self, Write};

use inkswitch_core::add::Addition;
use inkswitch_core::Profile;

use crate::backup::Place;
use crate::write::words::{back, firmware, quoted, slot, still_in_download_mode};
use crate::Port;

/// The firmware to add.
pub(super) struct New<'a> {
    pub(super) file: &'a str,
    pub(super) name: &'a str,
    pub(super) has_hash: bool,
}

/// What the owner reads before the yes.
pub(super) fn explain(
    new: &New,
    addition: &Addition,
    begin: usize,
    port: &Port,
    profile: &Profile,
    place: &Place,
    out: &mut dyn Write,
) -> io::Result<()> {
    writeln!(out, "\nThis would write a firmware to the reader:")?;
    writeln!(out, "  \"{}\" goes into the {} slot.", new.name, slot(addition.slot))?;
    match &addition.goes {
        Some(goes) if begin == 0 => {
            writeln!(out, "  {} goes. After this it is only in the new backup.", firmware(goes))?;
        }
        Some(goes) => writeln!(out, "  {} goes. It is in the backup of the first run.", firmware(goes))?,
        None => writeln!(out, "  Nothing was in that slot.")?,
    }
    let starts = if addition.unchosen { "It starts from now on" } else { "It is still the one that starts" };
    writeln!(out, "  {} stays. {starts}, until you choose another in the menu.", firmware(&addition.stays))?;
    if !addition.named {
        writeln!(out, "  The names that you gave could not be read, so these are what the firmwares call themselves.")?;
    }
    if !new.has_hash {
        writeln!(out, "  The file carries no hash, so nobody can tell whether it was damaged on its way.")?;
    }
    writeln!(out, "  The loader, the partition table and the card stay as they are.")?;
    writeln!(
        out,
        "\ninkswitch cannot tell whether the file was made for this reader. One for another device with the"
    )?;
    writeln!(out, "same chip may show nothing. Then press Reset, and choose the other firmware in the menu.")?;
    writeln!(out, "Both firmwares keep their settings and networks in the same place on the reader. One may not find")?;
    writeln!(out, "its own again after the other ran. The books on the card are not part of that.")?;
    if begin > 0 {
        writeln!(out, "\nAn addition was cut off here. This goes on where it stopped.")?;
    }
    writeln!(out, "\nNobody has tried this on a reader yet. It ran in an emulator only.")?;
    writeln!(out, "Charge the reader, leave it on the cable, and keep this computer awake until the end.")?;
    writeln!(
        out,
        "If it is cut off, the same command goes on where it stopped. The firmware that stays still starts."
    )?;
    writeln!(out, "Whenever you want the reader as it was before this, this is the way:")?;
    back(port, profile, place, out)?;
    writeln!(out)
}

pub(super) fn go_on(
    new: &New,
    addition: &Addition,
    port: &Port,
    profile: &Profile,
    place: &Place,
    out: &mut dyn Write,
) -> io::Result<()> {
    still_in_download_mode(out)?;
    writeln!(out, "Do not reset it. Leave it on the cable, and run this again:")?;
    writeln!(
        out,
        "  inkswitch add {} --backup {} --name {} --slot {}",
        quoted(new.file),
        quoted(&place.file.to_string_lossy()),
        quoted(new.name),
        addition.slot + 1
    )?;
    writeln!(out, "If you cannot do that now: it stays awake like this, and uses its battery.")?;
    writeln!(out, "Reset starts a firmware, or the boot menu. You can still run this again later, unless you choose")?;
    writeln!(out, "another firmware in between. Then begin again, with a new name for the backup.")?;
    writeln!(out, "If running it again does not help, this brings the reader back as it was:")?;
    back(port, profile, place, out)
}

pub(super) fn done(new: &New, addition: &Addition, place: &Place, out: &mut dyn Write) -> io::Result<()> {
    writeln!(out, "\"{}\" is on the reader, and the chip has what was written.", new.name)?;
    writeln!(out, "To start it, press Reset and choose it in the boot menu.")?;
    if addition.goes.is_some() {
        writeln!(out, "The firmware that went is in {}. Keep it if you may want it again.", place.file.display())?;
    }
    Ok(())
}
