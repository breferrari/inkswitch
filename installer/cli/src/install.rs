//! `inkswitch install`: the only code that has a reader written to. The core decides what is written, and in which order.

mod words;

use std::fs::{self, OpenOptions};
use std::io::{self, BufRead, Write};
use std::path::Path;
use std::time::SystemTime;

use inkswitch_core::backup::{Description, Hashes};
use inkswitch_core::install::{firmwares, plan, Built, CheckedBackup, Part, Plan};
use inkswitch_core::{FlashRange, Inkswitch, Profile, Refusal};

use crate::backup::{load, Place};
use crate::esptool::{Esptool, Problem};
use crate::files::{create, date, there, with_ending, write_whole};
use crate::{ask, say, End, Port};

const FIRMWARES: &str = include_str!("../../../profiles/firmwares.txt");
/// The names that the two builds give their files.
const BUILT: [&str; 2] = ["bootloader.bin", "inkswitch_menu.bin"];

/// What an install needs before it looks at a reader.
pub(crate) struct Ready {
    place: Place,
    description: Description,
    backup: CheckedBackup,
    build: String,
    built: Built,
    names: Vec<String>,
}

/// How it ended, and so whether the reader may restart.
enum Outcome {
    /// Nothing was written, for a reason that was said.
    Refused,
    /// All of it is there.
    Done,
    /// A write has begun, and not all of it is there.
    Stopped,
}

/// Reads the backup and the build. `None` if it was told what is wrong with them.
pub(crate) fn prepare(file: &str, build: &str, names: &[&str], out: &mut dyn Write) -> io::Result<Option<Ready>> {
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
    let mut images = Vec::new();
    for name in BUILT {
        let path = Path::new(build).join(name);
        match fs::read(&path) {
            Ok(image) => images.push(image),
            Err(e) => {
                writeln!(out, "{} of the build cannot be read ({e}).", path.display())?;
                return Ok(None);
            }
        }
    }
    let [loader, menu] = <[Vec<u8>; 2]>::try_from(images).unwrap_or_default();
    let names = names.iter().map(|n| (*n).to_owned()).collect();
    let (build, built) = (build.to_owned(), Built { loader, menu });
    Ok(Some(Ready { place, description, backup, build, built, names }))
}

pub(crate) fn run(
    esptool: &Esptool,
    port: &Port,
    profiles: &[Profile],
    ready: &Ready,
    input: &mut dyn BufRead,
    out: &mut dyn Write,
) -> io::Result<End> {
    writeln!(out, "Looking at the reader on {}. Nothing is written before you type yes.", port.name)?;
    writeln!(out, "Its screen stays as it is until the end.")?;
    let outcome = install(esptool, port, profiles, ready, input, out);
    if let Ok(Outcome::Stopped) = outcome {
        // No restart: a firmware that runs now may change otadata, and then the list cannot go on.
        return Ok(End::Failure);
    }
    // Whatever happened before: a reader that stays in download mode looks broken to its owner.
    let restarted = esptool.restart();
    let end = match outcome? {
        Outcome::Done if restarted.is_ok() => End::Success,
        Outcome::Done | Outcome::Stopped => End::Failure,
        Outcome::Refused => {
            writeln!(out, "Nothing was written to the reader.")?;
            End::Refusal
        }
    };
    say::restarted(&restarted, out)?;
    Ok(end)
}

fn install(
    esptool: &Esptool,
    port: &Port,
    profiles: &[Profile],
    ready: &Ready,
    input: &mut dyn BufRead,
    out: &mut dyn Write,
) -> io::Result<Outcome> {
    let report = ask(esptool, profiles, out)?.report;
    say::report(&report, "inkswitch writes nothing to this reader, because", out)?;
    let profile = profiles.iter().find(|p| report.refusals.is_empty() && Some(&p.model) == report.model.as_ref());
    let Some(profile) = profile else {
        let table = |r: &Refusal| matches!(r, Refusal::TableFault(_) | Refusal::TableChecksum | Refusal::UnknownTable);
        if report.refusals.iter().any(table) {
            writeln!(out, "If an install was cut off on this reader, this brings it back as it was:")?;
            words::way_back(port, profiles.iter().filter(|p| p.usb == port.usb), ready, out)?;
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
    let Some(begin) = begin(esptool, profile, ready, &plan, out)? else {
        // The menu app writes the record at its first start, so a reader with all of it is seldom as the list left it.
        if report.inkswitch == Some(Inkswitch::Whole) {
            writeln!(out, "But inkswitch is on this reader, and there is nothing to go on with.")?;
            writeln!(out, "To start the other firmware, press Reset and choose it in the boot menu.")?;
        }
        return Ok(Outcome::Refused);
    };

    words::explain(&plan, begin, port, profile, ready, out)?;
    write!(out, "Type yes to write to the reader: ")?;
    out.flush()?;
    let mut typed = String::new();
    input.read_line(&mut typed)?;
    writeln!(out)?;
    let Some(writes) = plan.writes(&typed) else {
        return Ok(Outcome::Refused);
    };
    if begin == writes.len() {
        writeln!(out, "inkswitch is installed already, from this backup and with these names.")?;
        return Ok(Outcome::Done);
    }
    // The question may have stood there for hours, and the reader may have run or be another one since.
    if self::begin(esptool, profile, ready, &plan, out)? != Some(begin) {
        writeln!(out, "The reader changed while the question was open. Run it again.")?;
        return Ok(Outcome::Refused);
    }
    if let Err(e) = save_originals(ready, &plan).and_then(|()| note(ready, "an install begins")) {
        writeln!(out, "The original loader and table cannot be saved beside the backup: {e}.")?;
        return Ok(Outcome::Refused);
    }
    // From here on a failure to print must not end the program: that would leave the list half done.
    for (i, write) in writes.iter().enumerate().skip(begin) {
        let step = format!("{} of {}, {}", i + 1, writes.len(), words::what(write.part));
        let _ = writeln!(out, "{step}").and_then(|()| out.flush());
        // The note is a help for later. Without it the install is as good.
        let _ = note(ready, &step);
        if let Err(problem) = one(esptool, &plan, write, out) {
            let _ = writeln!(out, "\nStopped at {step}: {problem}");
            let _ = words::go_on(write.part, port, profile, ready, &names, out);
            return Ok(Outcome::Stopped);
        }
    }
    let _ = note(ready, "installed");
    let _ = writeln!(out, "inkswitch is on the reader, and the chip has what was written.");
    let _ = writeln!(out, "Keep the backup and the files beside it: remove needs them.");
    Ok(Outcome::Done)
}

/// One write, and the comparisons around it.
fn one(
    esptool: &Esptool,
    plan: &Plan,
    write: &inkswitch_core::install::Write,
    out: &mut dyn Write,
) -> Result<(), Problem> {
    let mut waiting = |seconds: u64| {
        let _ = writeln!(out, "  {seconds} seconds").and_then(|()| out.flush());
    };
    // The second firmware leaves its old place now, and until the end of the list nothing but the first one starts.
    let first = &plan.first;
    if write.part == Part::Firmware(1) && !esptool.holds(first.offset, &first.bytes, &mut waiting)? {
        return Err(Problem::Failed("the firmware in the first slot is not the one of the backup".to_owned()));
    }
    esptool.write(write.offset, &write.bytes, &mut waiting)?;
    if esptool.holds(write.offset, &write.bytes, &mut waiting)? {
        return Ok(());
    }
    let range = write.range();
    Err(Problem::Failed(format!(
        "the flash does not hold what was written from {:#x} to {:#x}. If this happens again, the flash may be worn",
        range.start, range.end
    )))
}

/// A range in parts of up to 1 MB.
fn pieces(range: FlashRange, flash_size: u32) -> impl Iterator<Item = FlashRange> {
    const PIECE: u32 = 1 << 20;
    let end = range.offset() + range.length();
    let begins = (range.offset()..end).step_by(PIECE as usize);
    begins.filter_map(move |at| FlashRange::new(at, PIECE.min(end - at), flash_size))
}

/// Leaves the flash as it is if the bytes are not as many as the range has: then the core finds that it differs.
fn put(flash: &mut [u8], range: FlashRange, bytes: &[u8]) {
    let begin = range.offset() as usize;
    if let Some(place) = flash.get_mut(begin..begin + range.length() as usize).filter(|p| p.len() == bytes.len()) {
        place.copy_from_slice(bytes);
    }
}

/// With which write to begin, for the reader that the backup is from. `None` if it was told why there is none.
fn begin(
    esptool: &Esptool,
    profile: &Profile,
    ready: &Ready,
    plan: &Plan,
    out: &mut dyn Write,
) -> io::Result<Option<usize>> {
    let mut state = || -> Result<Option<usize>, Problem> {
        if esptool.mac()? != ready.description.mac {
            return Err(Problem::Failed("this backup is from another reader".to_owned()));
        }
        writeln!(out, "Comparing the reader with the backup.")?;
        let mut flash = vec![0xFF; profile.flash_bytes as usize];
        let mut waiting = |seconds: u64| {
            let _ = writeln!(out, "  {seconds} seconds").and_then(|()| out.flush());
        };
        for range in plan.compared() {
            if esptool.holds(range.offset(), ready.backup.bytes(*range), &mut waiting)? {
                put(&mut flash, *range, ready.backup.bytes(*range));
                continue;
            }
            // To read all of it would take minutes, and most of it is the same.
            for piece in pieces(*range, profile.flash_bytes) {
                let bytes = ready.backup.bytes(piece);
                if esptool.holds(piece.offset(), bytes, &mut waiting)? {
                    put(&mut flash, piece, bytes);
                } else {
                    put(&mut flash, piece, &esptool.flash(piece)?);
                }
            }
        }
        Ok(plan.done(&ready.backup, &flash))
    };
    match state() {
        Ok(Some(begin)) => Ok(Some(begin)),
        Ok(None) => {
            writeln!(out, "The reader is not as the backup has it, and not as an install that was cut off leaves it.")?;
            writeln!(out, "Something was written to it since, or the names are not those of the first run.")?;
            Ok(None)
        }
        Err(problem) => {
            writeln!(out, "inkswitch cannot be installed: {problem}.")?;
            Ok(None)
        }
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

/// Tells whoever finds the backup later that a newer one may hold inkswitch. It has the date and the step, and nothing
/// about the reader.
fn note(ready: &Ready, step: &str) -> io::Result<()> {
    let path = with_ending(&ready.place.file, ".install");
    let mut file = if there(&path) { OpenOptions::new().append(true).open(&path)? } else { create(&path)? };
    writeln!(file, "{} {step}", date(SystemTime::now()))
}
