//! `inkswitch add`: a backup, and then a released image into the slot beside another firmware.

mod words;

use std::fs;
use std::io::{self, BufRead, Write};

use inkswitch_core::add::{check_name, fits, plan, Released};
use inkswitch_core::lead::{Found, Job, Work};
use inkswitch_core::Revisions;

use crate::ask;
use crate::write::own::{Change, Own, Went, Writes};
use crate::write::steps::Hands;
use crate::write::words::ask_name;
use crate::write::{Outcome, Reader, FIRMWARES};

pub(super) const CHANGE: Change = Change {
    note: ".add",
    a: "an addition",
    done: "added",
    cannot: "The firmware cannot be added",
    already: "The firmware is on the reader already",
    since: "another firmware was chosen",
};

/// What an addition needs before it looks at a reader.
pub(crate) struct Ready {
    pub(super) own: Own,
    /// As the owner named it.
    file: String,
    image: Vec<u8>,
    name: Option<String>,
    /// 0 or 1.
    slot: Option<u8>,
}

/// Reads the image, and the backup if an earlier run made it. `None` if it was told what is wrong with them.
pub(crate) fn prepare(
    backup: &str,
    file: &str,
    name: Option<&str>,
    slot: Option<u8>,
    out: &mut dyn Write,
) -> io::Result<Option<Ready>> {
    let image = match fs::read(file) {
        Ok(image) => image,
        Err(e) => {
            writeln!(out, "{file} cannot be read ({e}).")?;
            return Ok(None);
        }
    };
    let Some(own) = Own::prepare(backup, &CHANGE, out)? else { return Ok(None) };
    Ok(Some(Ready { own, file: file.to_owned(), image, name: name.map(str::to_owned), slot }))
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
    // All that can be known of the image and the name comes before the backup, which takes minutes.
    let revisions = Revisions::of(&asked.answers);
    let released = match Released::new(profile, revisions, &ready.image) {
        Ok(released) => released,
        Err(why) => return refused(&why, out),
    };
    let name = match &ready.name {
        Some(name) => name.clone(),
        None => ask_name("the new firmware", released.suggested(FIRMWARES).as_deref(), input, out)?,
    };
    if let Err(why) = check_name(&name) {
        return refused(&why, out);
    }
    let Some(backup) = own.backup(reader, &asked, out)? else { return Ok(Outcome::Refused) };
    let (description, backup) = backup;
    let addition = match plan(profile, backup, &released, &name, ready.slot, FIRMWARES) {
        Ok(addition) => addition,
        Err(why) => {
            own.stays(out)?;
            return refused(&why, out);
        }
    };

    let hands = Hands { esptool, file: None };
    let job = Job { address: &description.mac, work: Work::List(backup.before(), &addition.steps) };
    let new = words::New { file: &ready.file, name: &name, has_hash: released.has_hash(), keeps: released.keeps() };
    let explain = |found: &Found, out: &mut dyn Write| {
        let unsaved = addition.unsaved(backup, &released, &found.flash, FIRMWARES);
        let now = words::Now { begin: found.begin, unsaved };
        words::explain(&new, &addition, &now, port, profile, &own.place, out)
    };
    let writes = Writes { hands, job: &job, steps: &addition.steps, originals: None };
    match own.carry_out(&writes, &CHANGE, true, &explain, input, out)? {
        Went::Refused => return Ok(Outcome::Refused),
        Went::Already => {}
        Went::Done => drop(words::done(&new, &addition, &own.place, out)),
        Went::Stopped(stopped) => {
            let _ = words::go_on(&new, &addition, stopped.at, port, profile, &own.place, out);
            return Ok(Outcome::Stopped);
        }
    }
    Ok(Outcome::Done)
}

fn refused(why: &dyn std::fmt::Display, out: &mut dyn Write) -> io::Result<Outcome> {
    writeln!(out, "{}: {why}.", CHANGE.cannot)?;
    Ok(Outcome::Refused)
}
