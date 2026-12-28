//! What the owner reads and types during an install.

use std::io::{self, BufRead, Write};

use inkswitch_core::install::{Kept, Part, Plan};
use inkswitch_core::Profile;

use super::Ready;
use crate::esptool::KEEP;
use crate::{say, Port};

/// For a shell, whatever is in it.
fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

fn slot(number: u8) -> &'static str {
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
    }
}

pub(super) fn ask_names(
    found: &[(u8, Option<String>)],
    input: &mut dyn BufRead,
    out: &mut dyn Write,
) -> io::Result<Vec<String>> {
    let mut names = Vec::new();
    for (from, suggested) in found {
        write!(out, "A name for the firmware in the {} slot, as the boot menu will show it", slot(*from))?;
        if let Some(name) = suggested {
            write!(out, ". Enter alone takes \"{name}\"")?;
        }
        write!(out, ": ")?;
        out.flush()?;
        let mut typed = String::new();
        input.read_line(&mut typed)?;
        writeln!(out)?;
        let typed = typed.trim();
        // The end of the input is no Enter, and takes nothing by itself: the yes will be missing too.
        names.push(if typed.is_empty() { suggested.clone().unwrap_or_default() } else { typed.to_owned() });
    }
    Ok(names)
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
    for Kept { name, from, to } in &plan.kept {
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
    writeln!(out, "  The loader, the partition table and the end of the second slot are replaced.")?;
    writeln!(out, "  Settings, networks and the card stay as they are.")?;
    if begin > 0 {
        writeln!(out, "An install was cut off here. This goes on where it stopped.")?;
    }
    writeln!(out, "\nNobody has tried this on a reader yet. It ran in an emulator only.")?;
    writeln!(out, "Charge the reader, leave it on the cable, and keep this computer awake until the end.")?;
    writeln!(out, "If it is cut off, the same command with the same backup goes on where it stopped.")?;
    writeln!(out, "Until then the reader may start the other firmware than you are used to.")?;
    writeln!(out, "If it is cut off while the loader or the table is written, the reader does not start.")?;
    writeln!(out, "Then, and whenever you want it as it was, this is the way back:")?;
    way_back(port, std::iter::once(profile), ready, out)?;
    writeln!(out)
}

/// The command that was tried on a reader, in docs/proofs/p1-read-restore.md.
pub(super) fn way_back<'a>(
    port: &Port,
    profiles: impl Iterator<Item = &'a Profile>,
    ready: &Ready,
    out: &mut dyn Write,
) -> io::Result<()> {
    let (keep, file) = (KEEP.join(" "), quoted(&ready.place.file.to_string_lossy()));
    writeln!(out, "  esptool --port {} write-flash {keep} 0 {file}", quoted(&port.name))?;
    say::download_mode(profiles, out)
}

pub(super) fn go_on(
    part: Part,
    port: &Port,
    profile: &Profile,
    ready: &Ready,
    names: &[String],
    out: &mut dyn Write,
) -> io::Result<()> {
    writeln!(
        out,
        "The reader should be in download mode still, with a screen that stands still. If it changes or reacts to"
    )?;
    writeln!(out, "keys, a firmware has started. Then put it into download mode by hand, as below, before you go on.")?;
    writeln!(out, "Do not reset it. Leave it on the cable, and run this again with the same backup:")?;
    let file = quoted(&ready.place.file.to_string_lossy());
    write!(out, "  inkswitch install --backup {file} --build {}", quoted(&ready.build))?;
    names.iter().try_for_each(|n| write!(out, " --name {}", quoted(n)))?;
    writeln!(out, "\nIf you cannot do that now: it stays awake like this, and uses its battery.")?;
    if matches!(part, Part::Loader | Part::Table) {
        writeln!(out, "Reset does not help: it may not start before this was run again or the backup is back.")?;
    } else {
        writeln!(out, "Reset starts a firmware, or the boot menu. You can still run this again later.")?;
    }
    writeln!(out, "If running it again does not help, this brings the reader back as it was:")?;
    way_back(port, std::iter::once(profile), ready, out)
}
