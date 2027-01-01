//! `inkswitch remove`: a backup, and then the core's list of pieces that takes inkswitch off a reader.

mod words;

use std::io::{self, BufRead, Write};

use inkswitch_core::lead::{Found, Job, Work};
use inkswitch_core::remove::{fits, originals, plan};
use inkswitch_core::{Inkswitch, Loader, Profile};

use crate::ask;
use crate::backup::Place;
use crate::write::own::{checked, Backup, Change, Own, Went, Writes};
use crate::write::steps::Hands;
use crate::write::{Outcome, Reader, FIRMWARES};

pub(super) const CHANGE: Change = Change {
    note: ".remove",
    a: "a removal",
    done: "removed",
    cannot: "inkswitch cannot be removed",
    already: "inkswitch is removed already",
    since: "another firmware was chosen",
};

/// What a removal needs before it looks at a reader.
pub(crate) struct Ready {
    pub(super) own: Own,
    originals: (Place, Backup),
    keep: u8,
}

/// Reads the originals, and the backup if an earlier run made it. `None` if it was told what is wrong with them.
pub(crate) fn prepare(file: &str, saved: &str, keep: u8, out: &mut dyn Write) -> io::Result<Option<Ready>> {
    let saved = Place::of(saved)?;
    let Some(own) = Own::prepare(file, &CHANGE, out)? else { return Ok(None) };
    let Some(originals) = checked(&saved, out)? else { return Ok(None) };
    Ok(Some(Ready { own, originals: (saved, originals), keep }))
}

pub(super) fn run(reader: Reader, ready: &Ready, input: &mut dyn BufRead, out: &mut dyn Write) -> io::Result<Outcome> {
    let Reader { esptool, port, profiles } = reader;
    let own = &ready.own;
    let asked = ask(esptool, profiles, out)?;
    if let Err(why) = fits(&asked.report, own.earlier().is_some()) {
        writeln!(out, "inkswitch cannot be removed: {why}.")?;
        return Ok(Outcome::Refused);
    }
    // After a cut the reader's table may say nothing. The backup knows the model then.
    let model = own.earlier().map(|(d, _)| &d.model).or(asked.report.model.as_ref());
    let Some(profile) = profiles.iter().find(|p| Some(&p.model) == model) else {
        writeln!(out, "inkswitch cannot be removed: no profile is for this model.")?;
        return Ok(Outcome::Refused);
    };
    // Before the backup, which takes minutes.
    if !same_originals(reader, profile, ready, out)? {
        return Ok(Outcome::Refused);
    }
    let Some(backup) = own.backup(reader, &asked, out)? else { return Ok(Outcome::Refused) };
    let (description, backup) = backup;
    let removal = match plan(profile, backup, &ready.originals.1 .1, ready.keep, FIRMWARES) {
        Ok(removal) => removal,
        Err(why) => {
            writeln!(out, "inkswitch cannot be removed: {why}.")?;
            own.stays(out)?;
            return Ok(Outcome::Refused);
        }
    };

    let hands = Hands { esptool, file: None };
    let job = Job { address: &description.mac, work: Work::List(backup.before(), &removal.steps) };
    let whole = asked.report.loader == Some(Loader::Ours) && asked.report.inkswitch == Some(Inkswitch::Whole);
    let explain =
        |found: &Found, out: &mut dyn Write| words::explain(&removal, found.begin, port, profile, &own.place, out);
    let writes = Writes { hands, job: &job, steps: &removal.steps, originals: None };
    match own.carry_out(&writes, &CHANGE, whole, &explain, input, out)? {
        Went::Refused => return Ok(Outcome::Refused),
        Went::Already => {}
        Went::Done => drop(words::done(&removal, &own.place, out)),
        Went::Stopped(stopped) => {
            let _ = words::go_on(stopped.state, port, profile, ready, out);
            return Ok(Outcome::Stopped);
        }
    }
    Ok(Outcome::Done)
}

/// Whether the originals are this very reader's. Says so if not, and shows no address.
fn same_originals(reader: Reader, profile: &Profile, ready: &Ready, out: &mut dyn Write) -> io::Result<bool> {
    let (_, (description, saved)) = &ready.originals;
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
