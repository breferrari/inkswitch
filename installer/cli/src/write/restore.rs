//! `inkswitch restore`: writes a whole backup back to the reader that it is from, in one write.
//!
//! esptool gets the backup's own file and no copy, because it holds saved networks and passwords. So the file is looked at
//! again before and after the write: it may have changed since its check.

use std::fs;
use std::io::{self, BufRead, Write};

use inkswitch_core::backup::Description;
use inkswitch_core::restore::range;
use inkswitch_core::steps::is_yes;
use inkswitch_core::{inside, FlashRange, Inkswitch, Report};

use super::words::{quoted, still_in_download_mode, way_back};
use super::{add, install, note, remove, typed, waiting, Outcome, Reader};
use crate::backup::{load, Place};
use crate::esptool::Problem;
use crate::files::{there, with_ending};
use crate::{ask, say};

/// A backup that passed its check.
pub(crate) struct Ready {
    place: Place,
    description: Description,
    flash: Vec<u8>,
}

/// Reads the backup. `None` if it was told what is wrong with it.
pub(crate) fn prepare(file: &str, out: &mut dyn Write) -> io::Result<Option<Ready>> {
    let place = Place::of(file)?;
    Ok(load(&place, out)?.map(|(description, flash)| Ready { place, description, flash }))
}

pub(super) fn run(reader: Reader, ready: &Ready, input: &mut dyn BufRead, out: &mut dyn Write) -> io::Result<Outcome> {
    let asked = ask(reader.esptool, reader.profiles, out)?;
    let range = match range(&asked.report, asked.answers.whole_flash(), &ready.description) {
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
    let same = reader.esptool.holds_file(range.offset(), &ready.place.file, &mut waiting(out));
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

    let holds = inside(reader.profiles, &ready.description.chip, ready.flash.clone());
    explain(reader, ready, &holds, out)?;
    if !is_yes(&typed(input, out)?) {
        return Ok(Outcome::Refused);
    }
    // The question may have stood there for hours, and another reader may be on the cable by now.
    if !same_reader(reader, ready, out)? {
        return Ok(Outcome::Refused);
    }
    if !unchanged(ready) {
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
    // What began from this backup is undone now. Whoever finds its files later should know.
    for ending in [install::NOTE, remove::CHANGE.note, add::CHANGE.note] {
        if there(&with_ending(&ready.place.file, ending)) {
            let _ = note(&ready.place, ending, "restored");
        }
    }
    let _ = writeln!(out, "The reader has the whole backup: its chip has the same MD5.");
    Ok(Outcome::Done)
}

/// The one write, and the chip's comparison after it.
fn write(reader: Reader, range: FlashRange, ready: &Ready, out: &mut dyn Write) -> Result<(), Problem> {
    let file = &ready.place.file;
    reader.esptool.write_file(range.offset(), file, &mut waiting(out))?;
    let _ = writeln!(out, "Comparing it with the backup.").and_then(|()| out.flush());
    if !reader.esptool.holds_file(range.offset(), file, &mut waiting(out))? {
        return Err(Problem::Failed("the flash does not hold what was written".to_owned()));
    }
    if !unchanged(ready) {
        return Err(Problem::Failed("the backup's file changed while it was written".to_owned()));
    }
    Ok(())
}

/// Whether the file still holds what passed the check.
fn unchanged(ready: &Ready) -> bool {
    fs::read(&ready.place.file).is_ok_and(|now| now == ready.flash)
}

/// Whether the backup is from the reader that is connected. Says so if not, and shows no address.
fn same_reader(reader: Reader, ready: &Ready, out: &mut dyn Write) -> io::Result<bool> {
    match reader.esptool.mac() {
        Ok(mac) if mac == ready.description.mac => return Ok(true),
        Ok(_) => writeln!(out, "The backup cannot be written to this reader: it is from another reader.")?,
        Err(problem) => writeln!(out, "The reader does not say which one it is: {problem}.")?,
    }
    Ok(false)
}

/// What the owner reads before the yes.
fn explain(reader: Reader, ready: &Ready, holds: &Report, out: &mut dyn Write) -> io::Result<()> {
    let Description { model, date, .. } = &ready.description;
    let model = if model.is_empty() { "a reader of a model that was not known" } else { model };
    writeln!(out, "\nThis would write the whole backup to the reader:")?;
    writeln!(out, "  {}", ready.place.file.display())?;
    writeln!(out, "  read on {date} from {model}. In it is:\n")?;
    say::report(holds, "What is in it fits no reader that inkswitch knows, because", out)?;
    if matches!(holds.inkswitch, Some(Inkswitch::Whole | Inkswitch::Partial(_))) {
        writeln!(
            out,
            "\nThis backup holds inkswitch. For the reader as it was before, take the backup from before the"
        )?;
        writeln!(out, "install. The file beside it that ends in .install says when that was.")?;
    }
    writeln!(
        out,
        "\nEverything on the reader is replaced. What came to it since that day is gone, unless another backup"
    )?;
    writeln!(out, "has it: firmwares, settings, saved networks, and what a firmware keeps about your books.")?;
    writeln!(out, "The card stays as it is.")?;
    writeln!(
        out,
        "\nNobody has tried this command on a reader yet. The same write was done on one with esptool alone."
    )?;
    writeln!(out, "It takes some minutes. Charge the reader, leave it on the cable, and keep this computer awake.")?;
    writeln!(
        out,
        "If it is cut off, the reader does not start until this was run again. That is safe, as often as it takes."
    )?;
    writeln!(out, "Without inkswitch, this does the same:")?;
    back(reader, ready, out)?;
    writeln!(out)
}

fn go_on(reader: Reader, ready: &Ready, out: &mut dyn Write) -> io::Result<()> {
    still_in_download_mode(out)?;
    writeln!(out, "Leave it on the cable, and run this again. It is safe, and writes all of it once more:")?;
    writeln!(out, "  inkswitch restore {}", quoted(&ready.place.file.to_string_lossy()))?;
    writeln!(
        out,
        "Until then the reader may not start, and Reset does not help. It stays awake and uses its battery."
    )?;
    writeln!(out, "Without inkswitch, this does the same:")?;
    back(reader, ready, out)
}

fn back(reader: Reader, ready: &Ready, out: &mut dyn Write) -> io::Result<()> {
    let profiles = reader.profiles.iter().filter(|p| p.usb == reader.port.usb);
    way_back(reader.port, profiles, &ready.place, out)
}
