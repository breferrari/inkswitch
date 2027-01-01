//! `inkswitch update`: a backup, and then the menu app and the loader of another build, and nothing else.

mod words;

use std::io::{self, BufRead, Write};

use inkswitch_core::install::Built;
use inkswitch_core::lead::{Found, Job, Work};
use inkswitch_core::update::{fits, may_mark, parts, plan};
use inkswitch_core::{Inkswitch, Profile};

use crate::ask;
use crate::esptool::{Esptool, Problem};
use crate::write::own::{Change, Own, Went, Writes};
use crate::write::steps::Hands;
use crate::write::{build, waiting, Outcome, Reader, FIRMWARES};

pub(super) const CHANGE: Change = Change {
    note: ".update",
    a: "an update",
    done: "updated",
    cannot: "inkswitch cannot be updated",
    already: "This build of inkswitch is on the reader already",
    since: "this is another build than the one that was cut off",
};

/// What an update needs before it looks at a reader.
pub(crate) struct Ready {
    pub(super) own: Own,
    /// The folder, as the owner named it.
    build: String,
    built: Built,
}

/// Reads the build, and the backup if an earlier run made it. `None` if it was told what is wrong with them.
pub(crate) fn prepare(file: &str, folder: &str, out: &mut dyn Write) -> io::Result<Option<Ready>> {
    let Some(built) = build::read(folder, out)? else { return Ok(None) };
    let Some(own) = Own::prepare(file, &CHANGE, out)? else { return Ok(None) };
    Ok(Some(Ready { own, build: folder.to_owned(), built }))
}

pub(super) fn run(reader: Reader, ready: &Ready, input: &mut dyn BufRead, out: &mut dyn Write) -> io::Result<Outcome> {
    let Reader { esptool, port, profiles } = reader;
    let own = &ready.own;
    let asked = ask(esptool, profiles, out)?;
    let report = &asked.report;
    if let Err(why) = fits(report, own.earlier().is_some()) {
        return refused(&why, out);
    }
    // After a cut in the table the reader's own may say nothing. The backup knows the model then.
    let model = own.earlier().map(|(d, _)| &d.model).or(report.model.as_ref());
    let Some(profile) = profiles.iter().find(|p| Some(&p.model) == model) else {
        return refused(&"no profile is for this model", out);
    };
    // All that can be known of the build comes before the backup, which takes minutes.
    if own.earlier().is_none() && !may_mark(report) {
        match is_there(esptool, profile, &ready.built, out) {
            Ok(Ok(false)) => {}
            Ok(Ok(true)) => {
                writeln!(out, "{}. There is nothing to write, and no backup was made.", CHANGE.already)?;
                return Ok(Outcome::Done);
            }
            Ok(Err(why)) => return refused(&why, out),
            Err(problem) => return refused(&problem, out),
        }
    }
    let Some(backup) = own.backup(reader, &asked, out)? else { return Ok(Outcome::Refused) };
    let (description, backup) = backup;
    let update = match plan(profile, backup, &ready.built, FIRMWARES) {
        Ok(update) => update,
        Err(why) => {
            own.stays(out)?;
            return refused(&why, out);
        }
    };

    let hands = Hands { esptool, file: None };
    let job = Job { address: &description.mac, work: Work::List(backup.before(), &update.steps) };
    let whole = report.inkswitch == Some(Inkswitch::Whole);
    let explain = |found: &Found, out: &mut dyn Write| {
        words::explain(&update, found.begin, report, port, profile, &own.place, out)
    };
    let writes = Writes { hands, job: &job, steps: &update.steps, originals: None };
    match own.carry_out(&writes, &CHANGE, whole, &explain, input, out)? {
        Went::Refused => return Ok(Outcome::Refused),
        Went::Already => {}
        Went::Done => drop(words::done(&update, &own.place, out)),
        Went::Stopped(stopped) => {
            let _ = words::go_on(&update, stopped.state, port, profile, ready, out);
            return Ok(Outcome::Stopped);
        }
    }
    Ok(Outcome::Done)
}

/// Whether the reader has both parts of this build. The inner error is a build that cannot be written.
fn is_there(
    esptool: &Esptool,
    profile: &Profile,
    built: &Built,
    out: &mut dyn Write,
) -> Result<Result<bool, inkswitch_core::update::UpdateRefusal>, Problem> {
    let parts = match parts(profile, built) {
        Ok(parts) => parts,
        Err(why) => return Ok(Err(why)),
    };
    let mut waiting = waiting(out);
    for part in &parts {
        if !esptool.holds(part.offset, &part.bytes, &mut waiting)? {
            return Ok(Ok(false));
        }
    }
    Ok(Ok(true))
}

fn refused(why: &dyn std::fmt::Display, out: &mut dyn Write) -> io::Result<Outcome> {
    writeln!(out, "{}: {why}.", CHANGE.cannot)?;
    Ok(Outcome::Refused)
}
