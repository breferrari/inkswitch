//! `inkswitch restore`: writes a whole backup back to the reader that it is from, in one write. Or to another reader of the
//! same model, after a full backup of that one.
//!
//! esptool gets the backup's own file and no copy, because it holds saved networks and passwords. So the file is looked at
//! again before and after the write: it may have changed since its check.

use std::fs;
use std::io::{self, BufRead, Write};

use inkswitch_core::backup::{CheckedBackup, Description};
use inkswitch_core::lead::{Found, Job, Lead, Stopped, Why, Work};
use inkswitch_core::restore::{between, range, Target};
use inkswitch_core::{inside, FlashRange, Inkswitch, Profile, Report, Revisions};

use super::own::{Change, Own};
use super::steps::{Ended, Hands};
use super::words::{quoted, still_in_download_mode, way_back};
use super::{add, install, note, remove, typed, update, waiting, Outcome, Reader};
use crate::backup::{load, Place};
use crate::files::{there, with_ending};
use crate::{ask, say, Asked};

/// A restore to another reader. Its note is beside the backup of the reader that is written to.
const OTHER: Change = Change {
    note: ".other-reader",
    a: "a restore from another reader",
    done: "written",
    cannot: "The backup cannot be written to this reader",
    already: "The reader is as the backup has it",
    since: "another backup was written",
};

/// A backup that passed its check.
struct Backup {
    place: Place,
    description: Description,
    flash: Vec<u8>,
}

impl Backup {
    fn read(file: &str, out: &mut dyn Write) -> io::Result<Option<Self>> {
        let place = Place::of(file)?;
        Ok(load(&place, out)?.map(|(description, flash)| Self { place, description, flash }))
    }

    fn holds(&self, profiles: &[Profile]) -> Report {
        inside(profiles, &self.description.chip, self.flash.clone())
    }

    /// Whether the file still holds what passed the check.
    fn unchanged(&self) -> bool {
        fs::read(&self.place.file).is_ok_and(|now| now == self.flash)
    }
}

/// What is written, and what protects the reader.
pub(crate) struct Ready {
    backup: Backup,
    /// The backup that is made of the reader first, if the other one is from another reader.
    own: Option<Own>,
}

impl Ready {
    fn command(&self) -> String {
        let own = self.own.as_ref().map(|own| format!(" --other-reader --backup {}", name(&own.place)));
        format!("inkswitch restore {}{}", name(&self.backup.place), own.unwrap_or_default())
    }
}

fn name(place: &Place) -> String {
    quoted(&place.file.to_string_lossy())
}

/// Reads the backup. `own` is the new file for that of the reader which is written to, if it is another one, or the file
/// of an earlier run. `None` if it was told what is wrong with them.
pub(crate) fn prepare(file: &str, own: Option<&str>, out: &mut dyn Write) -> io::Result<Option<Ready>> {
    let Some(backup) = Backup::read(file, out)? else { return Ok(None) };
    let Some(own) = own else { return Ok(Some(Ready { backup, own: None })) };
    let Some(own) = Own::prepare(own, &OTHER, out)? else { return Ok(None) };
    Ok(Some(Ready { backup, own: Some(own) }))
}

pub(super) fn run(reader: Reader, ready: &Ready, input: &mut dyn BufRead, out: &mut dyn Write) -> io::Result<Outcome> {
    let asked = ask(reader.esptool, reader.profiles, out)?;
    let range = match range(&asked.report, asked.answers.whole_flash(), &ready.backup.description) {
        Ok(range) => range,
        Err(why) => return refused(&why, out),
    };
    let mac = match reader.esptool.mac() {
        Ok(mac) => mac,
        Err(problem) => return refused(&problem, out),
    };
    if !may_go(reader, ready, &asked, &mac, out)? {
        return Ok(Outcome::Refused);
    }
    writeln!(out, "Comparing the reader with the backup.")?;
    let same = reader.esptool.holds_file(range.offset(), &ready.backup.place.file, &mut waiting(out));
    match same {
        Ok(false) => {}
        Ok(true) => {
            // An earlier run may have ended between its write and its note. Its backup is no longer that of a cut.
            if let Some(own) = ready.own.as_ref().filter(|own| own.under_way()) {
                let _ = note(&own.place, OTHER.note, OTHER.done);
            }
            writeln!(out, "{}. There is nothing to write.", OTHER.already)?;
            return Ok(Outcome::Done);
        }
        Err(problem) => return refused(&problem, out),
    }

    let own = match &ready.own {
        Some(own) => match protect(reader, own, &asked, range, out)? {
            Some(protection) => Some(protection),
            None => return Ok(Outcome::Refused),
        },
        None => None,
    };
    explain(reader, ready, own.as_ref(), out)?;
    // Whatever is on the reader is written over, so there is no write to go on with.
    let found = Found { begin: 0, flash: Vec::new() };
    let Some(lead) = Lead::new(&found, &typed(input, out)?) else {
        ready.own.as_ref().map_or(Ok(()), |own| own.stays(out))?;
        return Ok(Outcome::Refused);
    };
    let job = Job { address: &mac, work: Work::Whole(&ready.backup.flash) };
    let hands = Hands { esptool: reader.esptool, file: Some(&ready.backup.place.file) };
    let mut last = |out: &mut dyn Write| still_right(reader, range, ready, own.as_ref(), out);
    let stopped = match hands.go(&job, lead, &mut last, &|_| {}, out) {
        Ended::Done if ready.backup.unchanged() => None,
        Ended::Done => Some("the backup's file changed while it was written".to_owned()),
        Ended::Nothing(None) => return Ok(Outcome::Refused),
        Ended::Nothing(Some(Why::OtherReader)) => return refused(&"another reader is connected now", out),
        Ended::Nothing(Some(why)) => return refused(&why, out),
        Ended::Stopped(Stopped { why: Why::NotWritten(_), .. }) => {
            Some("the flash does not hold what was written".to_owned())
        }
        Ended::Stopped(stopped) => Some(stopped.why.to_string()),
    };
    if let Some(why) = stopped {
        let _ = writeln!(out, "\nThe restore stopped: {why}");
        let _ = go_on(reader, ready, out);
        return Ok(Outcome::Stopped);
    }
    if let Some(own) = &ready.own {
        let _ = note(&own.place, OTHER.note, OTHER.done);
    }
    // What began from the backup of this reader is undone now. Whoever finds its files later should know.
    let undone = [install::NOTE, remove::CHANGE.note, add::CHANGE.note, update::CHANGE.note, OTHER.note];
    for ending in undone.into_iter().filter(|_| ready.own.is_none()) {
        if there(&with_ending(&ready.backup.place.file, ending)) {
            let _ = note(&ready.backup.place, ending, "restored");
        }
    }
    let _ = writeln!(out, "The reader has the whole backup: its chip has the same MD5.");
    Ok(Outcome::Done)
}

fn refused(why: &dyn std::fmt::Display, out: &mut dyn Write) -> io::Result<Outcome> {
    writeln!(out, "{}: {why}.", OTHER.cannot)?;
    Ok(Outcome::Refused)
}

/// Whether the backup may go to the reader with this address: it is its own, or the owner allowed another one and the two
/// are of one kind. Says so if not, and shows no address.
fn may_go(reader: Reader, ready: &Ready, asked: &Asked, mac: &str, out: &mut dyn Write) -> io::Result<bool> {
    let Backup { description, .. } = &ready.backup;
    let Some(own) = &ready.own else {
        if description.mac != mac {
            refused(&"it is from another reader", out)?;
        }
        return Ok(description.mac == mac);
    };
    // After a cut the reader may not tell its model any more, and its own backup does.
    let model = match own.earlier() {
        Some((of, _)) if of.mac != mac => {
            writeln!(out, "The file after --backup is from another reader than the one that is connected.")?;
            writeln!(out, "Take a new name for the backup of this one.")?;
            return Ok(false);
        }
        Some((_, earlier)) => earlier.holds(reader.profiles).model,
        None => asked.report.model.clone(),
    };
    let to = Target { mac, revisions: Revisions::of(&asked.answers), model: model.as_deref() };
    if let Err(why) = between(description, &ready.backup.holds(reader.profiles), to) {
        refused(&why, out)?;
        return Ok(false);
    }
    Ok(true)
}

/// What brings the connected reader back, once another one's backup is on it.
struct Protection<'a> {
    place: &'a Place,
    date: &'a str,
    backup: &'a CheckedBackup,
    /// The reader is as this backup has it. After a cut it is not.
    saved: bool,
}

impl Protection<'_> {
    fn unchanged(&self) -> bool {
        fs::read(&self.place.file).is_ok_and(|now| self.backup.is(&now))
    }
}

/// Makes the backup of the connected reader, or takes that of a run that was cut off. `None` if it was told why there is
/// none.
fn protect<'a>(
    reader: Reader,
    own: &'a Own,
    asked: &Asked,
    range: FlashRange,
    out: &mut dyn Write,
) -> io::Result<Option<Protection<'a>>> {
    let mut saved = true;
    if own.earlier().is_some() {
        let same = reader.esptool.holds_file(range.offset(), &own.place.file, &mut waiting(out));
        saved = match same {
            Ok(same) => same,
            Err(problem) => {
                refused(&problem, out)?;
                return Ok(None);
            }
        };
        // What came to the reader since is not in this backup, so it must not be written over.
        if !saved && !own.under_way() {
            writeln!(out, "The reader is not as {} has it, and no restore was cut off.", own.place.file.display())?;
            writeln!(out, "Something came to it since, or {}. Take a new name for the backup.", OTHER.since)?;
            return Ok(None);
        }
    }
    let Some((description, backup)) = own.backup(reader, asked, out)? else { return Ok(None) };
    Ok(Some(Protection { place: &own.place, date: &description.date, backup, saved }))
}

/// Whether the files and the reader are as they were before the question, which may have stood there for hours. Says so if
/// not. Then it notes that the write begins.
fn still_right(
    reader: Reader,
    range: FlashRange,
    ready: &Ready,
    own: Option<&Protection>,
    out: &mut dyn Write,
) -> io::Result<bool> {
    if !ready.backup.unchanged() || own.is_some_and(|own| !own.unchanged()) {
        writeln!(out, "The backup's file changed while the question was open. Run it again.")?;
        return Ok(false);
    }
    if let Some(own) = own.filter(|own| own.saved) {
        let same = reader.esptool.holds_file(range.offset(), &own.place.file, &mut waiting(out));
        match same {
            Ok(true) => {}
            Ok(false) => {
                writeln!(out, "The reader changed while the question was open. Run it again.")?;
                return Ok(false);
            }
            Err(problem) => {
                refused(&problem, out)?;
                return Ok(false);
            }
        }
    }
    // The next run knows by this note that it may go on from the backup, so without it nothing begins.
    ready.own.as_ref().map_or(Ok(true), |own| own.note_begin(&OTHER, out))
}

/// What the owner reads before the yes.
fn explain(reader: Reader, ready: &Ready, own: Option<&Protection>, out: &mut dyn Write) -> io::Result<()> {
    let Backup { place, description: Description { model, date, .. }, .. } = &ready.backup;
    let holds = &ready.backup.holds(reader.profiles);
    let model = if model.is_empty() { "a reader of a model that was not known" } else { model };
    if own.is_some_and(|own| !own.saved) {
        writeln!(out, "\nA restore from another reader was cut off here. This writes all of it once more.")?;
        writeln!(
            out,
            "If the reader was brought back in another way since, such as with esptool, and used, what came to"
        )?;
        writeln!(out, "it is in no backup and is lost: answer no, and run this with a new name for its backup.")?;
    }
    writeln!(out, "\nThis would write the whole backup to the reader:")?;
    writeln!(out, "  {}", place.file.display())?;
    writeln!(out, "  read on {date} from {model}. In it is:\n")?;
    say::report(holds, "What is in it fits no reader that inkswitch knows, because", out)?;
    if matches!(holds.inkswitch, Some(Inkswitch::Whole | Inkswitch::Partial(_))) {
        writeln!(
            out,
            "\nThis backup holds inkswitch. For the reader as it was before, take the backup from before the"
        )?;
        writeln!(out, "install. The file beside it that ends in .install says when that was.")?;
    }
    if let Some(own) = own {
        explain_another(own, out)?;
    } else {
        writeln!(
            out,
            "\nEverything on the reader is replaced. What came to it since that day is gone, unless another backup"
        )?;
        writeln!(out, "has it: firmwares, settings, saved networks, and what a firmware keeps about your books.")?;
        writeln!(out, "The card stays as it is.")?;
        writeln!(out, "\nThis was tested on a reader, and on an emulated one.")?;
    }
    writeln!(out, "It takes some minutes. Charge the reader, leave it on the cable, and keep this computer awake.")?;
    writeln!(
        out,
        "If it is cut off, the reader does not start until this was run again. That is safe, as often as it takes."
    )?;
    writeln!(out, "Without inkswitch, this does the same:")?;
    back(reader, ready, out)?;
    writeln!(out)
}

/// What is different when the backup is from another reader. `own` is that of the reader which is connected.
fn explain_another(own: &Protection, out: &mut dyn Write) -> io::Result<()> {
    writeln!(
        out,
        "\nTHIS BACKUP IS FROM ANOTHER READER. It copies all that the other one keeps in its flash: its firmwares"
    )?;
    writeln!(
        out,
        "and settings, its saved networks and passwords, and what a firmware or a service may know that reader"
    )?;
    writeln!(out, "by, such as a sign-in or a key. A service may then take the two readers for one.")?;
    writeln!(out, "A firmware may not be able to read the copied passwords on another chip.")?;
    writeln!(
        out,
        "\nIt copies what belongs to the other reader's screen too. Readers of one model are sold with different"
    )?;
    writeln!(
        out,
        "screens, and the flash may say which one is in it. With the wrong one a firmware may draw badly or nothing,"
    )?;
    writeln!(
        out,
        "and margins that were set for the other screen come along. A firmware that starts on the other reader may"
    )?;
    writeln!(out, "also not start here.")?;
    writeln!(out, "\nEverything on the reader that is connected is replaced. The card stays as it is.")?;
    writeln!(out, "What was on it is then only in its own backup, read on {}. This brings it back:", own.date)?;
    writeln!(out, "  inkswitch restore {}", name(own.place))?;
    writeln!(
        out,
        "Before an install on this reader, make a new backup of it: an install takes none from another reader."
    )?;
    writeln!(out, "\nThis was tested on an emulated reader.")
}

fn go_on(reader: Reader, ready: &Ready, out: &mut dyn Write) -> io::Result<()> {
    still_in_download_mode(out)?;
    writeln!(out, "Leave it on the cable, and run this again. It is safe, and writes all of it once more:")?;
    writeln!(out, "  {}", ready.command())?;
    writeln!(
        out,
        "Until then the reader may not start, and Reset does not help. It stays awake and uses its battery."
    )?;
    writeln!(out, "Without inkswitch, this does the same:")?;
    back(reader, ready, out)
}

fn back(reader: Reader, ready: &Ready, out: &mut dyn Write) -> io::Result<()> {
    let profiles = reader.profiles.iter().filter(|p| p.usb == reader.port.usb);
    way_back(reader.port, profiles, &ready.backup.place, out)
}
