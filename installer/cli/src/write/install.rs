//! `inkswitch install`: writes the core's list of pieces, in the core's order.

mod words;

use std::fs;
use std::io::{self, BufRead, Write};

use inkswitch_core::backup::{CheckedBackup, Description, Hashes};
use inkswitch_core::install::{firmwares, plan, Built, Plan};
use inkswitch_core::lead::{Job, Lead, Why, Work};
use inkswitch_core::{Inkswitch, Refusal};

use crate::backup::{load, Place};
use crate::files::{there, with_ending, write_whole};
use crate::write::steps::{say, Ended, Hands};
use crate::write::words::way_back;
use crate::write::{build, note, typed, Outcome, Reader, FIRMWARES};
use crate::{ask, say};

/// The ending of the note beside the backup that an install began from.
pub(super) const NOTE: &str = ".install";

/// What an install needs before it looks at a reader.
pub(crate) struct Ready {
    pub(super) place: Place,
    description: Description,
    backup: CheckedBackup,
    build: String,
    built: Built,
    names: Vec<String>,
}

/// Reads the backup and the build. `None` if it was told what is wrong with them.
pub(crate) fn prepare(file: &str, folder: &str, names: &[&str], out: &mut dyn Write) -> io::Result<Option<Ready>> {
    let place = Place::of(file)?;
    let Some((description, flash)) = load(&place, out)? else {
        return Ok(None);
    };
    let backup = match CheckedBackup::new(&description, flash) {
        Ok(backup) => backup,
        Err(fault) => {
            writeln!(out, "{} does not pass: {fault}.", place.file.display())?;
            return Ok(None);
        }
    };
    let Some(built) = build::read(folder, out)? else { return Ok(None) };
    let names = names.iter().map(|n| (*n).to_owned()).collect();
    Ok(Some(Ready { place, description, backup, build: folder.to_owned(), built, names }))
}

pub(super) fn run(
    Reader { esptool, port, profiles }: Reader,
    ready: &Ready,
    input: &mut dyn BufRead,
    out: &mut dyn Write,
) -> io::Result<Outcome> {
    let report = ask(esptool, profiles, out)?.report;
    say::report(&report, "inkswitch writes nothing to this reader, because", out)?;
    let profile = profiles.iter().find(|p| report.refusals.is_empty() && Some(&p.model) == report.model.as_ref());
    let Some(profile) = profile else {
        if report.refusals.iter().any(Refusal::is_of_the_table) {
            writeln!(out, "If an install was cut off on this reader, this brings it back as it was:")?;
            way_back(port, profiles.iter().filter(|p| p.usb == port.usb), &ready.place, out)?;
        }
        return Ok(Outcome::Refused);
    };
    let found = match firmwares(profile, &report, &ready.backup, FIRMWARES) {
        Ok(found) => found,
        Err(why) => {
            writeln!(out, "inkswitch cannot be installed: {why}.")?;
            return Ok(Outcome::Refused);
        }
    };
    let names = if ready.names.is_empty() { words::ask_names(&found, input, out)? } else { ready.names.clone() };
    let plan = match plan(profile, &report, &ready.backup, &ready.built, &names) {
        Ok(plan) => plan,
        Err(why) => {
            writeln!(out, "inkswitch cannot be installed: {why}.")?;
            return Ok(Outcome::Refused);
        }
    };
    let hands = Hands { esptool, file: None };
    let job = Job { address: &ready.description.mac, work: Work::List(&ready.backup, &plan.steps) };
    let found = match hands.look(&job, out) {
        Ok(found) => found,
        Err(why) => {
            nothing(&why, out)?;
            // The menu app writes the record at its first start, so a reader with all of it is seldom as the list left it.
            if report.inkswitch == Some(Inkswitch::Whole) {
                writeln!(out, "But inkswitch is on this reader, and there is nothing to go on with.")?;
                writeln!(out, "To start the other firmware, press Reset, then Power, and choose it in the boot menu.")?;
            }
            return Ok(Outcome::Refused);
        }
    };

    words::explain(&plan, found.begin, port, profile, ready, out)?;
    let Some(lead) = Lead::new(&found, &typed(input, out)?) else {
        return Ok(Outcome::Refused);
    };
    if found.begin == plan.steps.count() {
        writeln!(out, "inkswitch is installed already, from this backup and with these names.")?;
        return Ok(Outcome::Done);
    }
    let mut last = |out: &mut dyn Write| {
        let saved = save_originals(ready, &plan).and_then(|()| note(&ready.place, NOTE, "an install begins"));
        if let Err(e) = &saved {
            writeln!(out, "The original loader and table cannot be saved beside the backup: {e}.")?;
        }
        Ok(saved.is_ok())
    };
    // The notes are a help for later. Without them the install is as good.
    let noted = |step: &str| drop(note(&ready.place, NOTE, step));
    match hands.go(&job, lead, &mut last, &noted, out) {
        Ended::Done => {}
        Ended::Nothing(why) => {
            if let Some(why) = why {
                nothing(&why, out)?;
                writeln!(out, "The reader changed while the question was open. Run it again.")?;
            }
            return Ok(Outcome::Refused);
        }
        Ended::Stopped(stopped) => {
            let _ = say(&stopped, out);
            let _ = words::go_on(stopped.state, port, profile, ready, &names, out);
            return Ok(Outcome::Stopped);
        }
    }
    noted("installed");
    let _ = writeln!(out, "inkswitch is on the reader, and the chip has what was written.");
    let _ = writeln!(out, "Keep the backup and the files beside it: remove needs them.");
    Ok(Outcome::Done)
}

/// Says why nothing is written.
fn nothing(why: &Why, out: &mut dyn Write) -> io::Result<()> {
    match why {
        Why::Changed => Ok(()),
        Why::Neither => {
            writeln!(out, "The reader is not as the backup has it, and not as an install that was cut off leaves it.")?;
            writeln!(out, "Something was written to it since, or the names are not those of the first run.")
        }
        why => writeln!(out, "inkswitch cannot be installed: {why}."),
    }
}

/// The original loader and table, with a description like that of a backup. An earlier run may have saved them already.
fn save_originals(ready: &Ready, plan: &Plan) -> io::Result<()> {
    let file = with_ending(&ready.place.file, ".originals");
    let description = Description { hashes: Hashes::of(&plan.originals), ..ready.description.clone() };
    let files = [(with_ending(&file, ".toml"), description.to_text().into_bytes()), (file, plan.originals.clone())];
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
