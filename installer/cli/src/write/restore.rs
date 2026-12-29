//! `inkswitch restore`: writes a whole backup back to the reader that it is from, in one write. Or to another reader of the
//! same model, if a checked backup of that one is there too.
//!
//! esptool gets the backup's own file and no copy, because it holds saved networks and passwords. So the file is looked at
//! again before and after the write: it may have changed since its check.

use std::fs;
use std::io::{self, BufRead, Write};

use inkswitch_core::backup::Description;
use inkswitch_core::restore::{between, range};
use inkswitch_core::steps::is_yes;
use inkswitch_core::{inside, FlashRange, Inkswitch, Profile, Report};

use super::words::{quoted, still_in_download_mode, way_back};
use super::{add, install, note, remove, typed, waiting, Outcome, Reader};
use crate::backup::{load, Place};
use crate::esptool::Problem;
use crate::files::{there, with_ending};
use crate::{ask, say};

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

    fn name(&self) -> String {
        quoted(&self.place.file.to_string_lossy())
    }
}

/// What is written, and what protects the reader.
pub(crate) struct Ready {
    backup: Backup,
    /// The backup of the reader that is written to, if the other one is from another reader.
    own: Option<Backup>,
}

impl Ready {
    /// The address of the reader that may be written to.
    fn mac(&self) -> &str {
        &self.own.as_ref().unwrap_or(&self.backup).description.mac
    }

    fn command(&self) -> String {
        let own = self.own.as_ref().map(|own| format!(" --other-reader --backup {}", own.name()));
        format!("inkswitch restore {}{}", self.backup.name(), own.unwrap_or_default())
    }
}

/// Reads the backup, and `own`, that of the reader which is written to if it is another one. `None` if it was told what is
/// wrong with them.
pub(crate) fn prepare(
    file: &str,
    own: Option<&str>,
    profiles: &[Profile],
    out: &mut dyn Write,
) -> io::Result<Option<Ready>> {
    let Some(backup) = Backup::read(file, out)? else { return Ok(None) };
    let Some(own) = own else { return Ok(Some(Ready { backup, own: None })) };
    let Some(own) = Backup::read(own, out)? else { return Ok(None) };
    let fits = between((&backup.description, &backup.holds(profiles)), (&own.description, &own.holds(profiles)));
    if let Err(why) = fits {
        writeln!(out, "The backup cannot be written to another reader: {why}.\nNothing was written to the reader.")?;
        return Ok(None);
    }
    Ok(Some(Ready { backup, own: Some(own) }))
}

pub(super) fn run(reader: Reader, ready: &Ready, input: &mut dyn BufRead, out: &mut dyn Write) -> io::Result<Outcome> {
    let asked = ask(reader.esptool, reader.profiles, out)?;
    let range = match range(&asked.report, asked.answers.whole_flash(), &ready.backup.description) {
        Ok(range) => range,
        Err(why) => {
            writeln!(out, "The backup cannot be written to this reader: {why}.")?;
            return Ok(Outcome::Refused);
        }
    };
    if !same_reader(reader, ready, out)? {
        return Ok(Outcome::Refused);
    }
    writeln!(out, "Comparing the reader with the backup.")?;
    let same = reader.esptool.holds_file(range.offset(), &ready.backup.place.file, &mut waiting(out));
    match same {
        Ok(false) => {}
        Ok(true) => {
            writeln!(out, "The reader is as the backup has it. There is nothing to write.")?;
            return Ok(Outcome::Done);
        }
        Err(problem) => {
            writeln!(out, "The reader cannot be compared with the backup: {problem}.")?;
            return Ok(Outcome::Refused);
        }
    }

    // Its own backup may be older than what is on the reader. That is said, and not refused: after a cut it is so too.
    let mut saved = true;
    if let Some(own) = &ready.own {
        let same = reader.esptool.holds_file(range.offset(), &own.place.file, &mut waiting(out));
        match same {
            Ok(same) => saved = same,
            Err(problem) => {
                writeln!(out, "The reader cannot be compared with its own backup: {problem}.")?;
                return Ok(Outcome::Refused);
            }
        }
    }

    explain(reader, ready, saved, out)?;
    if !is_yes(&typed(input, out)?) {
        return Ok(Outcome::Refused);
    }
    // The question may have stood there for hours, and another reader may be on the cable by now.
    if !same_reader(reader, ready, out)? {
        return Ok(Outcome::Refused);
    }
    if !ready.backup.unchanged() || ready.own.as_ref().is_some_and(|own| !own.unchanged()) {
        writeln!(out, "The backup's file changed while the question was open. Run it again.")?;
        return Ok(Outcome::Refused);
    }
    // From here on a failure to print must not end the program: that would leave the reader half written.
    let _ = writeln!(out, "Writing the whole flash.").and_then(|()| out.flush());
    let written = write(reader, range, ready, out);
    if let Err(problem) = written {
        let _ = writeln!(out, "\nThe restore stopped: {problem}");
        let _ = go_on(reader, ready, out);
        return Ok(Outcome::Stopped);
    }
    // What began from the backup of this reader is undone now. Whoever finds its files later should know.
    let (of_this_one, step) = match &ready.own {
        Some(own) => (own, "the backup of another reader was written"),
        None => (&ready.backup, "restored"),
    };
    for ending in [install::NOTE, remove::CHANGE.note, add::CHANGE.note] {
        if there(&with_ending(&of_this_one.place.file, ending)) {
            let _ = note(&of_this_one.place, ending, step);
        }
    }
    let _ = writeln!(out, "The reader has the whole backup: its chip has the same MD5.");
    Ok(Outcome::Done)
}

/// The one write, and the chip's comparison after it.
fn write(reader: Reader, range: FlashRange, ready: &Ready, out: &mut dyn Write) -> Result<(), Problem> {
    let file = &ready.backup.place.file;
    reader.esptool.write_file(range.offset(), file, &mut waiting(out))?;
    let _ = writeln!(out, "Comparing it with the backup.").and_then(|()| out.flush());
    if !reader.esptool.holds_file(range.offset(), file, &mut waiting(out))? {
        return Err(Problem::Failed("the flash does not hold what was written".to_owned()));
    }
    if !ready.backup.unchanged() {
        return Err(Problem::Failed("the backup's file changed while it was written".to_owned()));
    }
    Ok(())
}

/// Whether the reader that is connected is the one that may be written to. Says so if not, and shows no address.
fn same_reader(reader: Reader, ready: &Ready, out: &mut dyn Write) -> io::Result<bool> {
    match reader.esptool.mac() {
        Ok(mac) if mac == ready.mac() => return Ok(true),
        Ok(_) if ready.own.is_some() => {
            writeln!(out, "The file after --backup is not a backup of this reader, so this reader is not protected.")?;
        }
        Ok(_) => writeln!(out, "The backup cannot be written to this reader: it is from another reader.")?,
        Err(problem) => writeln!(out, "The reader does not say which one it is: {problem}.")?,
    }
    Ok(false)
}

/// What the owner reads before the yes.
fn explain(reader: Reader, ready: &Ready, saved: bool, out: &mut dyn Write) -> io::Result<()> {
    let Backup { place, description: Description { model, date, .. }, .. } = &ready.backup;
    let holds = &ready.backup.holds(reader.profiles);
    let model = if model.is_empty() { "a reader of a model that was not known" } else { model };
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
    if let Some(own) = &ready.own {
        explain_another(own, saved, out)?;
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

/// What is different when the backup is from another reader. `own` is that of the reader which is connected, and `saved`
/// whether the reader is still as it has it.
fn explain_another(own: &Backup, saved: bool, out: &mut dyn Write) -> io::Result<()> {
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
    writeln!(
        out,
        "What was on it is then only in its own backup, read on {}. This brings it back:",
        own.description.date
    )?;
    writeln!(out, "  inkswitch restore {}", own.name())?;
    writeln!(
        out,
        "Before an install on this reader, make a new backup of it: an install takes none from another reader."
    )?;
    if !saved {
        writeln!(
            out,
            "\nThe reader is not as its own backup has it any more. If this restore was cut off before, go on."
        )?;
        writeln!(
            out,
            "If not, what came to the reader since then is lost: to keep it, answer no and make a new backup."
        )?;
    }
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
