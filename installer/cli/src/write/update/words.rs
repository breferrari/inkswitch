//! What the owner reads during an update of inkswitch.

use std::io::{self, Write};

use inkswitch_core::lead::State;
use inkswitch_core::steps::Part;
use inkswitch_core::update::Update;
use inkswitch_core::{Note, Profile, Report};

use super::Ready;
use crate::backup::Place;
use crate::write::words::{back, capital, cut_in_the_table, judged, kept_apart, quoted, still_in_download_mode, what};
use crate::Port;

/// What the owner reads before the yes.
pub(super) fn explain(
    update: &Update,
    begin: usize,
    report: &Report,
    port: &Port,
    profile: &Profile,
    place: &Place,
    out: &mut dyn Write,
) -> io::Result<()> {
    writeln!(out, "\nThis would write another build of inkswitch to the reader:")?;
    for part in [Part::Menu, Part::Loader] {
        let how = if update.steps.parts().any(|p| p == part) { "is replaced" } else { "is that of the build already" };
        writeln!(out, "  {} {how}.", capital(&what(part)))?;
    }
    judged(update.pair.as_ref(), out)?;
    if let Some([first, second]) = &update.apart {
        let name = |of: &Option<String>, slot| of.clone().unwrap_or_else(|| format!("The one in the {slot} slot"));
        let (one, two) = (name(&first.0, "first"), name(&second.0, "second"));
        kept_apart([(&one, first.1), (&two, second.1)], out)?;
        writeln!(out, "  The partition table is written for that, as the last step.")?;
    }
    writeln!(out, "  Both firmwares, their settings, the names in the menu and the card stay as they are.")?;
    if report.notes.contains(&Note::RecordLater) {
        writeln!(
            out,
            "  A later version of inkswitch wrote the names. With an older build the menu may not show them."
        )?;
    }
    for part in &update.damaged {
        writeln!(out, "  {} was damaged when the backup was made. This mends it.", capital(&what(*part)))?;
    }
    if begin > 0 {
        writeln!(out, "An update was cut off here. This goes on where it stopped.")?;
    }
    writeln!(out, "\nThis command worked on one real reader. A cut was tried on an emulated one only.")?;
    writeln!(out, "Charge the reader, leave it on the cable, and keep this computer awake until the end.")?;
    writeln!(out, "If it is cut off, the same command goes on where it stopped.")?;
    if !update.damaged.contains(&Part::Loader) {
        writeln!(out, "If that is while the menu app is written, a firmware still starts: the one you used last, if there is one.")?;
    }
    writeln!(out, "If it is while the loader is written, the reader does not start and its screen does not change.")?;
    writeln!(out, "That is no damage: the same command mends it.")?;
    if update.apart.is_some() {
        cut_in_the_table(out)?;
    }
    if update.damaged.is_empty() {
        writeln!(out, "Then, and whenever you want the reader as it was, this is the way back:")?;
    } else {
        not_a_way_back(place, out)?;
        writeln!(out, "Only to have it as it was then:")?;
    }
    back(port, profile, place, out)?;
    writeln!(out)
}

fn not_a_way_back(place: &Place, out: &mut dyn Write) -> io::Result<()> {
    writeln!(out, "{} is a backup of the damaged reader.", place.file.display())?;
    writeln!(out, "It does not bring back one that works. Keep an earlier backup for that, if you have one.")
}

pub(super) fn go_on(
    update: &Update,
    state: State,
    port: &Port,
    profile: &Profile,
    ready: &Ready,
    out: &mut dyn Write,
) -> io::Result<()> {
    still_in_download_mode(out)?;
    writeln!(out, "Your firmwares and their settings were not touched.")?;
    writeln!(out, "Do not reset it. Leave it on the cable, and run this again:")?;
    let file = quoted(&ready.own.place.file.to_string_lossy());
    writeln!(out, "  inkswitch update --build {} --backup {file}", quoted(&ready.build))?;
    writeln!(out, "If you cannot do that now: it stays awake like this, and uses its battery.")?;
    writeln!(out, "An empty battery does no more harm than a reset.")?;
    if state == State::MayNotStart {
        writeln!(out, "Reset does not help: it may not start before this was run again or the backup is back.")?;
    } else {
        writeln!(out, "You may reset it: that starts a firmware, the one you used last if there is one. You can run this again later.")?;
    }
    if update.damaged.is_empty() {
        writeln!(out, "If running it again does not help, this brings the reader back as it was:")?;
    } else {
        not_a_way_back(&ready.own.place, out)?;
        writeln!(out, "Only to have it as it was then:")?;
    }
    back(port, profile, &ready.own.place, out)
}

pub(super) fn done(update: &Update, place: &Place, out: &mut dyn Write) -> io::Result<()> {
    writeln!(out, "The other build of inkswitch is on the reader, and the chip has what was written.")?;
    if !update.damaged.is_empty() {
        not_a_way_back(place, out)?;
        return writeln!(out, "Make a new one now, with inkswitch backup.");
    }
    writeln!(
        out,
        "To go back, run this with the build from before, so keep its folder. Or restore {}:",
        place.file.display()
    )?;
    writeln!(out, "it has the reader as it was, both old parts included.")
}
