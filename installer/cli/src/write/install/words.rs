//! What the owner reads and types during an install.

use std::io::{self, BufRead, Write};

use inkswitch_core::install::{Kept, Plan};
use inkswitch_core::lead::State;
use inkswitch_core::Profile;

use super::Ready;
use crate::write::words::{ask_name, judged, kept_apart, quoted, slot, still_in_download_mode, way_back};
use crate::Port;

pub(super) fn ask_names(
    found: &[(u8, Option<String>)],
    input: &mut dyn BufRead,
    out: &mut dyn Write,
) -> io::Result<Vec<String>> {
    let mut ask = |from, name: &Option<String>| {
        ask_name(&format!("the firmware in the {} slot", slot(from)), name.as_deref(), input, out)
    };
    found.iter().map(|(from, suggested)| ask(*from, suggested)).collect()
}

/// What the owner reads before the yes.
pub(super) fn explain(
    plan: &Plan,
    begin: usize,
    port: &Port,
    profile: &Profile,
    ready: &Ready,
    out: &mut dyn Write,
) -> io::Result<()> {
    writeln!(out, "\nThis would write inkswitch to the reader:")?;
    for Kept { name, from, to, .. } in &plan.kept {
        let (old, new) = (slot(*from), slot(*to));
        match (from, to) {
            (0, 0) => writeln!(out, "  \"{name}\" stays where it is, in the first slot.")?,
            (1, 1) => writeln!(out, "  \"{name}\" stays in the second slot, which begins at another place.")?,
            _ => writeln!(out, "  \"{name}\" moves from the {old} slot to the {new}.")?,
        }
    }
    for from in &plan.broken {
        writeln!(out, "  What is in the {} slot is not a whole firmware. It may be overwritten,", slot(*from))?;
        writeln!(out, "  and is then only in the backup.")?;
    }
    if let Some(chosen) = plan.kept.iter().find(|k| k.to == plan.chosen) {
        writeln!(out, "  \"{}\" is the one that starts, until you choose another in the menu.", chosen.name)?;
    }
    judged(plan.pair.as_ref(), out)?;
    if let ([first, second], true) = (plan.kept.as_slice(), plan.apart) {
        kept_apart([(&first.name, first.keeps), (&second.name, second.keeps)], out)?;
    }
    writeln!(out, "  The loader, the partition table and the end of the second slot are replaced.")?;
    writeln!(out, "  Settings, networks and the card stay as they are.")?;
    if begin > 0 {
        writeln!(out, "An install was cut off here. This goes on where it stopped.")?;
    }
    writeln!(out, "\nThis was tested on a reader, and on an emulated one.")?;
    writeln!(out, "Charge the reader, leave it on the cable, and keep this computer awake until the end.")?;
    writeln!(out, "If it is cut off, the same command with the same backup goes on where it stopped.")?;
    writeln!(out, "Until then the reader may start the other firmware than you are used to.")?;
    writeln!(out, "If it is cut off while the loader or the table is written, the reader does not start.")?;
    writeln!(out, "Then, and whenever you want it as it was, this is the way back:")?;
    way_back(port, std::iter::once(profile), &ready.place, out)?;
    writeln!(out)
}

pub(super) fn go_on(
    state: State,
    port: &Port,
    profile: &Profile,
    ready: &Ready,
    names: &[String],
    out: &mut dyn Write,
) -> io::Result<()> {
    still_in_download_mode(out)?;
    writeln!(out, "Do not reset it. Leave it on the cable, and run this again with the same backup:")?;
    let file = quoted(&ready.place.file.to_string_lossy());
    write!(out, "  inkswitch install --backup {file} --build {}", quoted(&ready.build))?;
    names.iter().try_for_each(|n| write!(out, " --name {}", quoted(n)))?;
    writeln!(out, "\nIf you cannot do that now: it stays awake like this, and uses its battery.")?;
    if state == State::MayNotStart {
        writeln!(out, "Reset does not help: it may not start before this was run again or the backup is back.")?;
    } else {
        writeln!(out, "You may reset it: that starts a firmware, or the boot menu, and you can still run this again later. But if")?;
        writeln!(out, "another firmware is chosen or one updates itself in between, this install cannot go on.")?;
    }
    writeln!(out, "If running it again does not help, this brings the reader back as it was:")?;
    way_back(port, std::iter::once(profile), &ready.place, out)
}
