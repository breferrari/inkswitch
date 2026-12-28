//! `inkswitch remove`: a backup, and then the core's list of pieces that takes inkswitch off a reader.

mod words;

use std::io::{self, BufRead, Write};

use inkswitch_core::backup::{BackupFault, CheckedBackup, Description};
use inkswitch_core::remove::{fits, originals, plan};
use inkswitch_core::{Inkswitch, Loader, Profile};

use crate::ask;
use crate::backup::{load, make_now, Place};
use crate::files::{there, with_ending};
use crate::write::steps::Job;
use crate::write::{note, typed, Outcome, Reader, FIRMWARES};

/// The ending of the note beside the backup that a removal began from.
pub(super) const NOTE: &str = ".remove";

/// What a removal needs before it looks at a reader.
pub(crate) struct Ready {
    place: Place,
    /// The backup of a removal that began already.
    earlier: Option<(Description, CheckedBackup)>,
    originals: (Place, Description, CheckedBackup),
    keep: u8,
}

/// Reads the originals, and the backup if an earlier run made it. `None` if it was told what is wrong with them.
pub(crate) fn prepare(file: &str, saved: &str, keep: u8, out: &mut dyn Write) -> io::Result<Option<Ready>> {
    let (place, saved) = (Place::of(file)?, Place::of(saved)?);
    // Without the note the file is somebody's backup, and a backup is never written over.
    let earlier = if there(&with_ending(&place.file, NOTE)) {
        let Some(backup) = checked(&place, out)? else { return Ok(None) };
        Some(backup)
    } else if place.is_free(out)? {
        None
    } else {
        return Ok(None);
    };
    let Some((description, bytes)) = checked(&saved, out)? else { return Ok(None) };
    Ok(Some(Ready { place, earlier, originals: (saved, description, bytes), keep }))
}

fn checked(place: &Place, out: &mut dyn Write) -> io::Result<Option<(Description, CheckedBackup)>> {
    let Some((description, bytes)) = load(place, out)? else { return Ok(None) };
    match CheckedBackup::new(&description, bytes) {
        Ok(backup) => Ok(Some((description, backup))),
        Err(fault) => {
            does_not_pass(place, &fault, out)?;
            Ok(None)
        }
    }
}

fn does_not_pass(place: &Place, fault: &BackupFault, out: &mut dyn Write) -> io::Result<()> {
    writeln!(out, "{} does not pass: {fault}.", place.file.display())
}

pub(super) fn run(reader: Reader, ready: &Ready, input: &mut dyn BufRead, out: &mut dyn Write) -> io::Result<Outcome> {
    let Reader { esptool, port, profiles } = reader;
    let asked = ask(esptool, profiles, out)?;
    if let Err(why) = fits(&asked.report, ready.earlier.is_some()) {
        writeln!(out, "inkswitch cannot be removed: {why}.")?;
        return Ok(Outcome::Refused);
    }
    // After a cut the reader's table may say nothing. The backup knows the model then.
    let model = ready.earlier.as_ref().map(|(d, _)| &d.model).or(asked.report.model.as_ref());
    let Some(profile) = profiles.iter().find(|p| Some(&p.model) == model) else {
        writeln!(out, "inkswitch cannot be removed: no profile is for this model.")?;
        return Ok(Outcome::Refused);
    };
    // Before the backup, which takes minutes.
    if !same_originals(reader, profile, ready, out)? {
        return Ok(Outcome::Refused);
    }
    let made;
    let (description, backup) = if let Some((description, backup)) = &ready.earlier {
        (description, backup)
    } else {
        writeln!(out, "First, a full backup of the reader as it is now. It takes some minutes.")?;
        let Some((description, bytes)) = make_now(esptool, port, profiles, &ready.place, &asked, out)? else {
            return Ok(Outcome::Refused);
        };
        match CheckedBackup::new(&description, bytes) {
            Ok(backup) => made = (description, backup),
            Err(fault) => {
                does_not_pass(&ready.place, &fault, out)?;
                return Ok(Outcome::Refused);
            }
        }
        (&made.0, &made.1)
    };
    let removal = match plan(profile, backup, &ready.originals.2, ready.keep, FIRMWARES) {
        Ok(removal) => removal,
        Err(why) => {
            writeln!(out, "inkswitch cannot be removed: {why}.")?;
            return Ok(Outcome::Refused);
        }
    };

    let (mac, flash_bytes) = (description.mac.as_str(), profile.flash_bytes);
    let job = Job { esptool, mac, backup, steps: &removal.steps, flash_bytes };
    let whole = asked.report.loader == Some(Loader::Ours) && asked.report.inkswitch == Some(Inkswitch::Whole);
    let Some(begin) = begin(&job, whole, out)? else {
        return Ok(Outcome::Refused);
    };
    if begin == removal.steps.count() {
        writeln!(out, "inkswitch is removed already. There is nothing to write.")?;
        return Ok(Outcome::Done);
    }
    words::explain(&removal, begin, port, profile, &ready.place, out)?;
    let Some(writes) = removal.steps.writes(&typed(input, out)?) else {
        if ready.earlier.is_none() {
            writeln!(out, "The backup stays. The next run needs a new name for its own.")?;
        }
        return Ok(Outcome::Refused);
    };
    // The question may have stood there for hours, and the reader may have run or be another one since.
    if self::begin(&job, whole, out)? != Some(begin) {
        writeln!(out, "The reader changed while the question was open. Run it again.")?;
        return Ok(Outcome::Refused);
    }
    // The next run knows by this note that it may go on from the backup, so without it nothing begins.
    if let Err(e) = note(&ready.place, NOTE, "a removal begins") {
        writeln!(out, "The note beside the backup cannot be written: {e}.")?;
        return Ok(Outcome::Refused);
    }
    let noted = |step: &str| drop(note(&ready.place, NOTE, step));
    if let Err(stopped) = job.go(writes, begin, noted, out) {
        let _ = stopped.say(out);
        let _ = words::go_on(stopped.part, port, profile, ready, out);
        return Ok(Outcome::Stopped);
    }
    noted("removed");
    let _ = words::done(&removal, &ready.place, out);
    Ok(Outcome::Done)
}

/// Whether the originals are this very reader's. Says so if not, and shows no address.
fn same_originals(reader: Reader, profile: &Profile, ready: &Ready, out: &mut dyn Write) -> io::Result<bool> {
    let (_, description, saved) = &ready.originals;
    if let Err(why) = originals(profile, saved) {
        writeln!(out, "inkswitch cannot be removed: {why}.")?;
        return Ok(false);
    }
    match reader.esptool.mac() {
        Ok(mac) if mac == description.mac => return Ok(true),
        Ok(_) => writeln!(out, "inkswitch cannot be removed: the originals are from another reader.")?,
        Err(problem) => writeln!(out, "The reader does not say which one it is: {problem}.")?,
    }
    Ok(false)
}

/// With which write to begin. `None` if it was told why there is none.
fn begin(job: &Job, whole: bool, out: &mut dyn Write) -> io::Result<Option<usize>> {
    match job.begin(out) {
        Ok(Some(begin)) => return Ok(Some(begin)),
        Ok(None) => {
            writeln!(out, "The reader is not as the backup has it, and not as a removal that was cut off leaves it.")?;
            writeln!(out, "Something was written to it since, or another firmware was chosen.")?;
            if whole {
                writeln!(out, "inkswitch is whole on it. Begin again, with a new name for the backup.")?;
            }
        }
        Err(problem) => writeln!(out, "inkswitch cannot be removed: {problem}.")?,
    }
    Ok(None)
}
