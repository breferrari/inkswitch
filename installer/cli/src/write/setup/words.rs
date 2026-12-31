//! What the owner reads during a set-up.

use std::io::{self, Write};

use inkswitch_core::add::{Held, Released};
use inkswitch_core::lead::State;
use inkswitch_core::setup::{Setup, Slot, Standing};
use inkswitch_core::steps::Part;
use inkswitch_core::Profile;

use super::Ready;
use crate::write::words::{
    back, firmware, judged, kept_apart, no_hash, quoted, same_places, slot, still_in_download_mode,
};
use crate::Port;

/// What all of the texts are about.
pub(super) struct Told<'a> {
    pub(super) setup: &'a Setup,
    /// As they were given or typed.
    pub(super) names: &'a [Option<String>; 2],
    pub(super) new: [Option<&'a Released>; 2],
    pub(super) ready: &'a Ready,
    pub(super) port: &'a Port,
    pub(super) profile: &'a Profile,
}

impl Told<'_> {
    /// Whether inkswitch comes with it.
    fn comes(&self) -> bool {
        self.setup.originals.is_some()
    }

    fn after(&self) -> impl Iterator<Item = (u8, &Slot)> {
        (0u8..).zip(&self.setup.after).filter_map(|(number, slot)| Some((number, slot.as_ref()?)))
    }
}

/// What the owner reads before the yes.
pub(super) fn explain(told: &Told, begin: usize, unsaved: &[Held], out: &mut dyn Write) -> io::Result<()> {
    let setup = told.setup;
    writeln!(out, "\nAfter this the reader would have:")?;
    for (number, after) in (0u8..).zip(&setup.after) {
        holds(number, after.as_ref(), told.comes(), out)?;
    }
    starts(told, out)?;
    goes(setup, begin, unsaved, out)?;
    let marks = !told.comes() && setup.steps.parts().any(|part| part == Part::Table);
    judged(setup.pair.as_ref(), out)?;
    if let ([Some(first), Some(second)], true) = (&setup.after, setup.apart) {
        kept_apart([(&first.name, first.keeps), (&second.name, second.keeps)], out)?;
    }
    if told.new.iter().flatten().any(|new| !new.has_hash()) {
        no_hash(out)?;
    }
    if told.comes() {
        writeln!(out, "  The loader, the partition table and the end of the second slot are replaced.")?;
        writeln!(out, "  Settings, networks and the card stay as they are.")?;
    } else if marks {
        writeln!(out, "  The partition table is written for that, as the last step.")?;
        writeln!(out, "  The loader and the card stay as they are.")?;
    } else {
        writeln!(out, "  The loader, the partition table and the card stay as they are.")?;
    }
    if told.new.iter().any(Option::is_some) {
        writeln!(
            out,
            "\ninkswitch cannot tell whether a file was made for this reader. One for another device with the"
        )?;
        writeln!(
            out,
            "same chip may show nothing. Then press Reset, then Power, and choose the other one in the menu."
        )?;
    }
    same_places(out)?;
    if begin > 0 {
        writeln!(out, "\nA set-up was cut off here. This goes on where it stopped.")?;
    }
    writeln!(out, "\nThis was tested on an emulated reader, and not on a real one yet.")?;
    writeln!(out, "Charge the reader, leave it on the cable, and keep this computer awake until the end.")?;
    writeln!(out, "If it is cut off, the same command goes on where it stopped.")?;
    writeln!(out, "Until then the reader may start another firmware than you are used to.")?;
    if told.comes() {
        writeln!(out, "If it is cut off while the loader or the table is written, the reader does not start.")?;
        writeln!(out, "Then it needs USB: run the same command again, or go one of the ways back below.")?;
    }
    if marks {
        writeln!(out, "If it is cut off in the last step, the partition table, the reader does not start.")?;
        writeln!(out, "Then it needs USB: go one of the ways back below.")?;
    }
    nothing(setup, out)?;
    doubtful(setup, out)?;
    writeln!(out, "Whenever you want the reader as it was before this, this is the way:")?;
    back(told.port, told.profile, &told.ready.own.place, out)?;
    writeln!(out)
}

fn holds(number: u8, after: Option<&Slot>, comes: bool, out: &mut dyn Write) -> io::Result<()> {
    let at = slot(number);
    let Some(Slot { name, standing, .. }) = after else { return writeln!(out, "  Nothing in the {at} slot.") };
    match standing {
        Standing::New => writeln!(out, "  \"{name}\" in the {at} slot. It is new."),
        Standing::Copied => {
            writeln!(
                out,
                "  \"{name}\" in the {at} slot. It moves there from the {} slot, because the",
                slot(1 - number)
            )?;
            writeln!(out, "  {at} one held nothing that starts, and something has to start while the rest is written.")
        }
        _ if comes && number == 1 => {
            writeln!(out, "  \"{name}\" in the {at} slot. It stays there, but the slot begins at another place.")
        }
        _ => writeln!(out, "  \"{name}\" in the {at} slot. It stays."),
    }
}

/// To somebody who keeps the firmware in the second slot and wants that one to start, while the first slot is empty.
pub(super) fn has_moved(out: &mut dyn Write) -> io::Result<()> {
    writeln!(
        out,
        "The one that is in the second slot now moves to the first, because that one is empty. Leave --start"
    )?;
    writeln!(out, "out, and it starts from there.")
}

fn starts(told: &Told, out: &mut dyn Write) -> io::Result<()> {
    let start = told.setup.start;
    let Some((_, after)) = told.after().find(|(number, _)| *number == start) else { return Ok(()) };
    writeln!(
        out,
        "  \"{}\", in the {} slot, is the one that starts, until you choose another in the menu.",
        after.name,
        slot(start)
    )?;
    if told.ready.start.is_none() {
        let why = match after.standing {
            Standing::Runs | Standing::Copied => "it is the one that starts now",
            Standing::New => "it is the only one",
            _ => "it is the one that stays",
        };
        writeln!(out, "  You named none with --start, so inkswitch took it: {why}.")?;
    }
    Ok(())
}

fn goes(setup: &Setup, begin: usize, unsaved: &[Held], out: &mut dyn Write) -> io::Result<()> {
    let left = if begin == 0 && unsaved.is_empty() {
        "After this it is only in the new backup"
    } else {
        "It is in the backup of the first run"
    };
    for name in &setup.goes {
        match name {
            Some(name) => writeln!(out, "  \"{name}\" goes. {left}.")?,
            None => writeln!(out, "  A firmware that does not say its name goes. {left}.")?,
        }
    }
    for number in &setup.broken {
        writeln!(out, "  What is in the {} slot is not a whole firmware. It may be overwritten,", slot(*number))?;
        writeln!(out, "  and is then only in the backup.")?;
    }
    for held in unsaved {
        writeln!(out, "  {} goes too. The run before put it there from another file.", firmware(held))?;
        writeln!(out, "  No backup has that one, so keep its file if you want it again.")?;
    }
    Ok(())
}

/// The first writes on a reader on which nothing starts.
fn nothing(setup: &Setup, out: &mut dyn Write) -> io::Result<()> {
    let last = setup.anchors.iter().take_while(|anchor| anchor.is_none()).count();
    if last == 0 {
        return Ok(());
    }
    let steps = if last == 1 { "step 1".to_owned() } else { format!("steps 1 to {last}") };
    writeln!(
        out,
        "No firmware on this reader starts now. If it is cut off in {steps} of {}, none does yet.",
        setup.steps.count()
    )?;
    writeln!(out, "Then run the same command again over USB.")
}

/// The writes in which a cut lets a firmware start that was not seen to work with the menu.
fn doubtful(setup: &Setup, out: &mut dyn Write) -> io::Result<()> {
    if setup.doubtful.is_empty() {
        return Ok(());
    }
    let numbers: Vec<String> = setup.doubtful.iter().map(|at| (at + 1).to_string()).collect();
    writeln!(
        out,
        "If it is cut off in step {} of {}, a firmware starts that was not seen to work with inkswitch.",
        numbers.join(", "),
        setup.steps.count()
    )?;
    writeln!(
        out,
        "If nothing changes on its screen then, run the same command again, or go one of the ways back, over USB."
    )
}

pub(super) fn go_on(told: &Told, state: State, out: &mut dyn Write) -> io::Result<()> {
    still_in_download_mode(out)?;
    writeln!(out, "Do not reset it. Leave it on the cable, and run this again:")?;
    write!(
        out,
        "  inkswitch setup --backup {} --build {}",
        quoted(&told.ready.own.place.file.to_string_lossy()),
        quoted(&told.ready.folder)
    )?;
    for ((option, wanted), name) in ["first", "second"].iter().zip(&told.ready.wanted).zip(told.names) {
        let what = wanted.file.as_ref().map_or_else(|| "keep".to_owned(), |(file, _)| quoted(file));
        write!(out, " --{option} {what}")?;
        if let Some(name) = name {
            write!(out, " --{option}-name {}", quoted(name))?;
        }
    }
    writeln!(out, " --start {}", told.setup.start + 1)?;
    writeln!(out, "If you cannot do that now: it stays awake like this, and uses its battery.")?;
    if state == State::MayNotStart {
        writeln!(out, "Reset does not help: it may not start before this was run again or the backup is back.")?;
    } else {
        writeln!(out, "You may reset it: that starts a firmware, or the boot menu, and you can still run this again later. But if")?;
        writeln!(out, "another firmware is chosen or one updates itself in between, this set-up cannot go on.")?;
    }
    writeln!(out, "If running it again does not help, this brings the reader back as it was:")?;
    back(told.port, told.profile, &told.ready.own.place, out)
}

pub(super) fn done(told: &Told, out: &mut dyn Write) -> io::Result<()> {
    writeln!(out, "Both slots are set up, and the chip has what was written.")?;
    writeln!(out, "To choose a firmware, press Reset, then Power. The boot menu opens.")?;
    let file = told.ready.own.place.file.display();
    if told.comes() {
        writeln!(out, "Keep {file} and the files beside it: remove needs them.")?;
    }
    if !told.setup.goes.is_empty() {
        writeln!(out, "What went is in {file}. Keep it if you may want it again.")?;
    }
    Ok(())
}
