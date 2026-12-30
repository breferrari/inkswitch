//! What the owner reads during an addition.

use std::io::{self, Write};

use inkswitch_core::add::{Addition, Held};
use inkswitch_core::apart::Keeps;
use inkswitch_core::lead::Place as At;
use inkswitch_core::steps::Part;
use inkswitch_core::Profile;

use crate::backup::Place;
use crate::write::words::{
    back, cut_in_the_table, firmware, kept_apart, no_hash, quoted, same_places, slot, still_in_download_mode,
};
use crate::Port;

/// The firmware to add.
pub(super) struct New<'a> {
    pub(super) file: &'a str,
    pub(super) name: &'a str,
    pub(super) has_hash: bool,
    pub(super) keeps: Keeps,
}

/// What is on the reader before the first write.
pub(super) struct Now {
    /// The write to begin with.
    pub(super) begin: usize,
    /// A firmware that goes and that no backup has.
    pub(super) unsaved: Option<Held>,
}

/// What the owner reads before the yes.
pub(super) fn explain(
    new: &New,
    addition: &Addition,
    now: &Now,
    port: &Port,
    profile: &Profile,
    place: &Place,
    out: &mut dyn Write,
) -> io::Result<()> {
    writeln!(out, "\nThis would write a firmware to the reader:")?;
    writeln!(out, "  \"{}\" goes into the {} slot.", new.name, slot(addition.slot))?;
    let lost = addition.goes.as_ref().filter(|_| addition.goes_whole);
    match lost {
        Some(goes) if now.begin == 0 && now.unsaved.is_none() => {
            writeln!(out, "  {} goes. After this it is only in the new backup.", firmware(goes))?;
        }
        Some(goes) => writeln!(out, "  {} goes. It is in the backup of the first run.", firmware(goes))?,
        None if addition.goes.is_some() => writeln!(out, "  That slot held no whole firmware, so none is lost there.")?,
        None if now.unsaved.is_some() => writeln!(out, "  Nothing was in that slot before the first run.")?,
        None => writeln!(out, "  Nothing was in that slot.")?,
    }
    if let Some(unsaved) = &now.unsaved {
        let too = if lost.is_some() { " too" } else { "" };
        writeln!(out, "  The run before put another file there: {} goes{too}.", firmware(unsaved))?;
        writeln!(out, "  No backup has that one, so keep its file if you want it again.")?;
    }
    writeln!(out, "  {} stays.", firmware(&addition.stays))?;
    let starts = match addition.chosen {
        Some(chosen) if chosen == addition.stays.slot => "It is still the one that starts",
        Some(_) if addition.goes_whole => "It starts from now on",
        before => {
            let why = if before.is_some() { "The chosen slot held none that starts" } else { "No firmware was chosen" };
            writeln!(out, "  {why}, so the boot menu opened at each start, also after a sleep.")?;
            "The one that stays is chosen from now on"
        }
    };
    writeln!(out, "  {starts}, until you choose another in the menu.")?;
    if !addition.named {
        writeln!(out, "  The names that you gave could not be read, so these are what the firmwares call themselves.")?;
    }
    if !new.has_hash {
        no_hash(out)?;
    }
    let stays = addition.stays.name.as_deref().unwrap_or("The firmware that stays");
    kept_apart([(new.name, new.keeps), (stays, addition.stays_keeps)], out)?;
    let marks = addition.steps.parts().any(|part| part == Part::Table);
    if marks {
        writeln!(out, "  The partition table is written for that, as the last step.")?;
        writeln!(out, "  The loader and the card stay as they are.")?;
    } else {
        writeln!(out, "  The loader, the partition table and the card stay as they are.")?;
    }
    writeln!(
        out,
        "\ninkswitch cannot tell whether the file was made for this reader. One for another device with the"
    )?;
    writeln!(out, "same chip may show nothing. Then press Reset, then Power, and choose the other one in the menu.")?;
    same_places(out)?;
    if now.begin > 0 {
        writeln!(out, "\nAn addition was cut off here. This goes on where it stopped.")?;
    }
    writeln!(out, "\nThis was tested on a reader, and on an emulated one.")?;
    writeln!(out, "Charge the reader, leave it on the cable, and keep this computer awake until the end.")?;
    writeln!(
        out,
        "If it is cut off, the same command goes on where it stopped. The firmware that stays still starts."
    )?;
    if marks {
        cut_in_the_table(out)?;
    }
    writeln!(out, "Whenever you want the reader as it was before this, this is the way:")?;
    back(port, profile, place, out)?;
    writeln!(out)
}

pub(super) fn go_on(
    new: &New,
    addition: &Addition,
    at: Option<At>,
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
    // The names that the owner gave come with the last write of the record.
    let names = addition.steps.parts().collect::<Vec<_>>().iter().rposition(|part| *part == Part::Record);
    if at.is_some_and(|at| Some(at.number) == names.map(|i| i + 1)) {
        writeln!(out, "Until that is done, the boot menu may show other names than the ones you gave.")?;
    }
    if at.is_some_and(|at| at.part == Some(Part::Table)) {
        writeln!(out, "If you cannot do that now: it stays awake like this, and uses its battery.")?;
        writeln!(out, "Reset does not help: it may not start before this was run again or the backup is back.")?;
    } else {
        writeln!(out, "If you cannot do that now, you may reset it: like this it stays awake, and uses its battery.")?;
        writeln!(
            out,
            "Reset starts a firmware, or the boot menu. You can still run this again later, unless you choose"
        )?;
        writeln!(out, "another firmware in between. Then begin again, with a new name for the backup.")?;
    }
    writeln!(out, "If running it again does not help, this brings the reader back as it was:")?;
    back(port, profile, place, out)
}

pub(super) fn done(new: &New, addition: &Addition, place: &Place, out: &mut dyn Write) -> io::Result<()> {
    writeln!(out, "\"{}\" is on the reader, and the chip has what was written.", new.name)?;
    writeln!(out, "To start it, press Reset, then Power, and choose it in the boot menu.")?;
    if addition.goes.is_some() && addition.goes_whole {
        writeln!(
            out,
            "The firmware that was there before is in {}. Keep it if you may want it again.",
            place.file.display()
        )?;
    }
    Ok(())
}
