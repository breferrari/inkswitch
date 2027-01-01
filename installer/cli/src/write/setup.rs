//! `inkswitch setup`: a backup, and then the core's list that puts inkswitch and what the owner wants into both slots.

mod words;

use std::fs;
use std::io::{self, BufRead, Write};

use inkswitch_core::add::{check_name, Released};
use inkswitch_core::install::Built;
use inkswitch_core::lead::{Found, Job, Work};
use inkswitch_core::package::{self, PackageRefusal};
use inkswitch_core::releases::Firmware;
use inkswitch_core::setup::{fits, plan, unsaved, Choice, Data, Setup, SetupRefusal, Wish};
use inkswitch_core::{Inkswitch, Profile, Refusal, Revisions};

use crate::known::{self, FIRMWARES};
use crate::write::own::{Change, Own, Went, Writes};
use crate::write::steps::Hands;
use crate::write::words::{ask_name, back, slot};
use crate::write::{build, Outcome, Reader};
use crate::{ask, say};

pub(super) const CHANGE: Change = Change {
    note: ".setup",
    a: "a set-up",
    done: "set up",
    cannot: "The reader cannot be set up",
    already: "The reader is set up like this already",
    since: "another firmware was chosen, or the files or the names are not those of the first run",
};

/// What the owner typed for both slots.
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Options<'a> {
    pub(crate) first: Option<&'a str>,
    pub(crate) second: Option<&'a str>,
    pub(crate) first_name: Option<&'a str>,
    pub(crate) second_name: Option<&'a str>,
    pub(crate) start: Option<&'a str>,
}

/// What the owner wants in one slot.
struct Wanted {
    /// The file as the owner named it, and what is in it. `None` keeps what is there.
    file: Option<(String, Vec<u8>)>,
    name: Option<String>,
}

/// The name for each slot, as far as one was given or typed.
type Names = [Option<String>; 2];

/// What a set-up needs before it looks at a reader.
pub(crate) struct Ready {
    pub(super) own: Own,
    folder: String,
    built: Built,
    wanted: [Wanted; 2],
    /// 0 or 1.
    start: Option<u8>,
    known: Vec<Firmware>,
}

/// Reads the build and the files, and the backup if an earlier run made it. `None` if it was told what is wrong with them.
/// `wanted` has what to keep or the file, and the name, for each slot.
pub(crate) fn prepare(
    backup: &str,
    folder: &str,
    wanted: [(&str, Option<&str>); 2],
    start: Option<u8>,
    out: &mut dyn Write,
) -> io::Result<Option<Ready>> {
    let known = match known::firmwares() {
        Ok(known) => known,
        Err(why) => {
            writeln!(out, "{why}")?;
            return Ok(None);
        }
    };
    let Some(built) = build::read(folder, out)? else { return Ok(None) };
    let [first, second] = wanted;
    let (Some(first), Some(second)) = (read(first, out)?, read(second, out)?) else { return Ok(None) };
    let Some(own) = Own::prepare(backup, &CHANGE, out)? else { return Ok(None) };
    Ok(Some(Ready { own, folder: folder.to_owned(), built, wanted: [first, second], start, known }))
}

fn read((what, name): (&str, Option<&str>), out: &mut dyn Write) -> io::Result<Option<Wanted>> {
    let file = match what {
        "keep" => None,
        file => match fs::read(file) {
            Ok(bytes) => Some((file.to_owned(), bytes)),
            Err(e) => {
                writeln!(out, "{file} cannot be read ({e}).")?;
                return Ok(None);
            }
        },
    };
    Ok(Some(Wanted { file, name: name.map(str::to_owned) }))
}

pub(super) fn run(reader: Reader, ready: &Ready, input: &mut dyn BufRead, out: &mut dyn Write) -> io::Result<Outcome> {
    let Reader { esptool, port, profiles } = reader;
    let own = &ready.own;
    let asked = ask(esptool, profiles, out)?;
    let report = &asked.report;
    say::report(report, "inkswitch writes nothing to this reader, because", out)?;
    let profile = profiles.iter().find(|p| report.refusals.is_empty() && Some(&p.model) == report.model.as_ref());
    let Some(profile) = profile else {
        if let Some(profile) = own.earlier().and_then(|(d, _)| profiles.iter().find(|p| p.model == d.model)) {
            if report.refusals.iter().any(Refusal::is_of_the_table) {
                writeln!(out, "The set-up was cut off in the partition table. This brings the reader back as it was:")?;
                back(port, profile, &own.place, out)?;
            }
        }
        return Ok(Outcome::Refused);
    };
    if let Err(why) = fits(report, own.earlier().is_some()) {
        return refused(&why, out);
    }

    // All that can be known of the files and their names comes before the backup, which takes minutes.
    let revisions = Revisions::of(&asked.answers);
    let mut files = Vec::new();
    for wanted in &ready.wanted {
        let Some((name, bytes)) = &wanted.file else {
            files.push(None);
            continue;
        };
        match released(profile, revisions, bytes) {
            Ok(released) => files.push(Some(released)),
            Err(why) => return refused(&format!("{name}: {why}"), out),
        }
    }
    let mut names = ready.wanted.each_ref().map(|w| w.name.clone());
    for ((number, name), file) in (0u8..).zip(&mut names).zip(&files) {
        if let (None, Some(released)) = (&name, file) {
            let what = format!("the new firmware for the {} slot", slot(number));
            *name = Some(ask_name(&what, released.suggested(FIRMWARES).as_deref(), input, out)?);
        }
        if let Some(Err(why)) = name.as_deref().map(check_name) {
            return refused(&why, out);
        }
    }
    let new = [files.first(), files.get(1)].map(|f| f.and_then(Option::as_ref));
    if ready.start.is_none() && new.iter().all(Option::is_some) {
        return refused(&SetupRefusal::NoStart, out);
    }

    let Some((description, backup)) = own.backup(reader, &asked, out)? else { return Ok(Outcome::Refused) };
    let plan = |names: &Names| {
        let choices = [0, 1].map(|slot| match (new[slot], names[slot].as_deref()) {
            (Some(new), name) => Choice::New(new, name.unwrap_or_default()),
            (None, name) => Choice::Keep(name),
        });
        let data = Data { rules: FIRMWARES, known: &ready.known };
        plan(profile, report, backup, &ready.built, Wish { choices, start: ready.start }, data)
    };
    let setup = match planned(&plan, new.map(|n| n.is_some()), &mut names, input, out)? {
        Ok(setup) => setup,
        Err(why) => {
            own.stays(out)?;
            let ended = refused(&why, out);
            if why == SetupRefusal::NothingToStart(1) && new[0].is_none() {
                words::has_moved(out)?;
            }
            return ended;
        }
    };

    let hands = Hands { esptool, file: None };
    let job = Job { address: &description.mac, work: Work::List(backup.before(), &setup.steps) };
    let whole = report.inkswitch == Some(Inkswitch::Whole);
    let told = words::Told { setup: &setup, names: &names, new, ready, port, profile };
    let explain = |found: &Found, out: &mut dyn Write| {
        let unsaved = unsaved(profile, backup, new, &found.flash, FIRMWARES);
        words::explain(&told, found.begin, &unsaved, out)
    };
    let originals = setup.originals.as_deref().map(|originals| (description, originals));
    let writes = Writes { hands, job: &job, steps: &setup.steps, originals };
    match own.carry_out(&writes, &CHANGE, whole, &explain, input, out)? {
        Went::Refused => return Ok(Outcome::Refused),
        Went::Already => {}
        Went::Done => drop(words::done(&told, out)),
        Went::Stopped(stopped) => {
            let _ = words::go_on(&told, stopped.state, out);
            return Ok(Outcome::Stopped);
        }
    }
    Ok(Outcome::Done)
}

/// The firmware of a file that is an app alone, or a maker's full package.
fn released(profile: &Profile, revisions: Option<Revisions>, file: &[u8]) -> Result<Released, String> {
    let app = match package::firmware(file, profile.flash_bytes) {
        Ok(app) => app,
        Err(PackageRefusal::App) => file,
        Err(why) => return Err(why.to_string()),
    };
    Released::new(profile, revisions, app).map_err(|why| why.to_string())
}

/// Plans it, and asks for the name of a firmware that stays and does not say its own.
fn planned(
    plan: &dyn Fn(&Names) -> Result<Setup, SetupRefusal>,
    is_new: [bool; 2],
    names: &mut Names,
    input: &mut dyn BufRead,
    out: &mut dyn Write,
) -> io::Result<Result<Setup, SetupRefusal>> {
    loop {
        let got = plan(names);
        let Err(SetupRefusal::NoName(number)) = got else { return Ok(got) };
        // The one in the second slot may move to the first, while the second gets a file.
        let at = if is_new[usize::from(number)] { 0 } else { usize::from(number) };
        if names[at].is_some() {
            return Ok(got);
        }
        names[at] = Some(ask_name(&format!("the firmware in the {} slot", slot(number)), None, input, out)?);
    }
}

fn refused(why: &dyn std::fmt::Display, out: &mut dyn Write) -> io::Result<Outcome> {
    writeln!(out, "{}: {why}.", CHANGE.cannot)?;
    Ok(Outcome::Refused)
}
