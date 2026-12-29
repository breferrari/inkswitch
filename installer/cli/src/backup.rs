//! `inkswitch backup`, and the check of a file that it made.

use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::time::SystemTime;

use inkswitch_core::backup::{Description, Hashes};
use inkswitch_core::{inside, Lock, Profile, Refusal};

use crate::esptool::{Esptool, Problem};
use crate::files::{date, give_name, others_can_read, there, with_ending, write_whole, Own};
use crate::{ask, say, Asked, End, Port};

/// The names that belong to one backup.
pub(crate) struct Place {
    pub(crate) file: PathBuf,
    pub(crate) description: PathBuf,
    unchecked: PathBuf,
}

impl Place {
    /// The path is made absolute, so that esptool cannot take a name that begins with `-` for an option.
    pub(crate) fn of(file: &str) -> io::Result<Self> {
        let file = std::path::absolute(file)?;
        Ok(Self { description: with_ending(&file, ".toml"), unchecked: with_ending(&file, ".unchecked"), file })
    }

    /// Whether a new backup can go here. Says why not.
    pub(crate) fn is_free(&self, out: &mut dyn Write) -> io::Result<bool> {
        if there(&self.unchecked) {
            let name = self.unchecked.display();
            writeln!(out, "{name} is there from a run that did not finish.")?;
            writeln!(out, "It may hold a reader's whole flash, with saved networks and passwords. Delete it first.")?;
            return Ok(false);
        }
        for path in [&self.file, &self.description] {
            if there(path) {
                writeln!(out, "{} exists. A backup never overwrites a file.", path.display())?;
                return Ok(false);
            }
        }
        Ok(true)
    }
}

pub(crate) fn make(
    esptool: &Esptool,
    port: &Port,
    profiles: &[Profile],
    place: &Place,
    out: &mut dyn Write,
) -> io::Result<End> {
    writeln!(out, "Reading the whole flash of the reader on {}. Nothing is written to it.", port.name)?;
    writeln!(out, "Its screen stays as it is for some minutes. It restarts at the end.")?;
    writeln!(out, "The file will hold all that the reader holds, saved networks and passwords included.")?;
    if cfg!(not(unix)) {
        writeln!(out, "Whoever can read its folder can read it: this system gives the file no rights of its own.")?;
    }
    writeln!(
        out,
        "If this is interrupted, delete {}. To start the reader, {}",
        place.unchecked.display(),
        say::BY_HAND
    )?;

    let read = ask(esptool, profiles, out).and_then(|asked| read(esptool, port, profiles, place, &asked, out));
    // Whatever happened before: a reader that stays in download mode looks broken to its owner.
    let restarted = esptool.restart();
    if restarted.is_ok() {
        say::restarted(&restarted, out)?;
    }
    let end = match read? {
        Some((description, unchecked)) => settle(&description, unchecked, place, out)?,
        None => {
            writeln!(out, "There is no backup.")?;
            End::Failure
        }
    };
    if end == End::Success && (others_can_read(&place.file) || others_can_read(&place.description)) {
        writeln!(out, "Others on this computer can read them, and with them your saved networks and passwords.")?;
        writeln!(out, "Probably this disk does not keep the rights that they were made with.")?;
        writeln!(out, "Move both files to another disk, and then take the rights of others away with chmod 600.")?;
    }
    if restarted.is_err() {
        // Last, because the owner has something to do.
        say::restarted(&restarted, out)?;
        return Ok(End::Failure);
    }
    Ok(end)
}

/// A backup in the middle of another command: the reader stays in download mode. `None` if it was told why there is none.
pub(crate) fn make_now(
    esptool: &Esptool,
    port: &Port,
    profiles: &[Profile],
    place: &Place,
    asked: &Asked,
    out: &mut dyn Write,
) -> io::Result<Option<(Description, Vec<u8>)>> {
    let Some((description, unchecked)) = read(esptool, port, profiles, place, asked, out)? else {
        writeln!(out, "There is no backup.")?;
        return Ok(None);
    };
    match settle(&description, unchecked, place, out)? {
        End::Success => load(place, out),
        _ => Ok(None),
    }
}

/// Gives a compared backup its name and its description.
fn settle(description: &Description, unchecked: Own, place: &Place, out: &mut dyn Write) -> io::Result<End> {
    let finished = give_name(&place.unchecked, &place.file).and_then(|()| {
        drop(unchecked);
        // Without its description the file is no backup, and it was ours a moment ago.
        write_whole(&place.description, |file| file.write_all(description.to_text().as_bytes()))
            .inspect_err(|_| drop(fs::remove_file(&place.file)))
    });
    if let Err(e) = finished {
        writeln!(out, "The backup could not be put in its place: {e}. There is no backup.")?;
        return Ok(End::Failure);
    }
    writeln!(out, "The backup is whole: the reader's chip has the same MD5.")?;
    writeln!(out, "  {}\n  {}", place.file.display(), place.description.display())?;
    writeln!(out, "Keep both, and share neither: they hold your saved networks and passwords.")?;
    Ok(End::Success)
}

/// Everything that needs the reader. `None` if it was told why there is no backup.
fn read<'a>(
    esptool: &Esptool,
    port: &Port,
    profiles: &[Profile],
    place: &'a Place,
    asked: &Asked,
    out: &mut dyn Write,
) -> io::Result<Option<(Description, Own<'a>)>> {
    let report = &asked.report;
    say::report(report, "inkswitch cannot be installed on this reader, because", out)?;
    if report.refusals.contains(&Refusal::NoAnswer) {
        say::download_mode(profiles.iter().filter(|p| p.usb == port.usb), out)?;
    }
    if report.refusals.contains(&Refusal::Locked(Lock::SecureDownload)) {
        writeln!(out, "Its flash cannot be read either: secure download mode allows no read.")?;
        return Ok(None);
    }
    let (Some(range), Some(flash_id)) = (asked.answers.whole_flash(), asked.answers.known_flash_id()) else {
        writeln!(out, "Its flash cannot be read, because its size is not known.")?;
        return Ok(None);
    };
    if report.refusals.contains(&Refusal::Locked(Lock::FlashEncryption)) {
        writeln!(out, "The file will hold the encrypted bytes. They are of use on this reader only.")?;
    }

    let mut attempt = || -> Result<(String, Hashes, Own<'a>), Problem> {
        let mac = esptool.mac()?;
        let unchecked = Own::create(&place.unchecked)?;
        // It is still empty, so the owner can stop in time. After the read it is said again, with what to do.
        if others_can_read(&place.unchecked) {
            writeln!(
                out,
                "Others on this computer can read what is put here. To keep them out, stop now with Ctrl-C,"
            )?;
            writeln!(out, "and make the backup on another disk.")?;
        }
        let mut waiting = |what: &str, seconds: u64| {
            let _ = writeln!(out, "{what}, {seconds} seconds").and_then(|()| out.flush());
        };
        esptool.whole_flash(range, &place.unchecked, &mut |s| waiting("Reading", s))?;
        unchecked.file.sync_all()?;
        // Before the comparison: a file that changes after this no longer has these hashes.
        let hashes = Hashes::of(&fs::read(&place.unchecked)?);
        if hashes.bytes != u64::from(range.length()) {
            return Err(Problem::Failed(format!("esptool read {} bytes of {}", hashes.bytes, range.length())));
        }
        esptool.compare(&place.unchecked, &mut |s| waiting("Comparing with the chip", s))?;
        Ok((mac, hashes, unchecked))
    };
    match attempt() {
        Err(problem) => {
            writeln!(out, "{problem}")?;
            Ok(None)
        }
        Ok((mac, hashes, unchecked)) => {
            let description = Description {
                model: report.model.clone().unwrap_or_default(),
                chip: report.chip.clone().unwrap_or_default(),
                revision: flash_id.revision.clone(),
                mac,
                date: date(SystemTime::now()),
                esptool: esptool.version().to_owned(),
                hashes,
            };
            Ok(Some((description, unchecked)))
        }
    }
}

/// The backup at a place with its description, if the one describes the other. Else says why not.
pub(crate) fn load(place: &Place, out: &mut dyn Write) -> io::Result<Option<(Description, Vec<u8>)>> {
    let name = place.file.display();
    let text = match fs::read_to_string(&place.description) {
        Ok(text) => text,
        Err(e) => {
            let description = place.description.display();
            writeln!(out, "{name} does not pass: its description {description} cannot be read ({e}).")?;
            return Ok(None);
        }
    };
    let flash = match fs::read(&place.file) {
        Ok(flash) => flash,
        Err(e) => {
            writeln!(out, "{name} cannot be read ({e}).")?;
            return Ok(None);
        }
    };
    match Description::parse(&text).and_then(|d| d.compare(&Hashes::of(&flash)).map(|()| d)) {
        Ok(description) => Ok(Some((description, flash))),
        Err(fault) => {
            writeln!(out, "{name} does not pass: {fault}.")?;
            Ok(None)
        }
    }
}

/// Needs no reader.
pub(crate) fn check(place: &Place, profiles: &[Profile], out: &mut dyn Write) -> io::Result<End> {
    let Some((description, flash)) = load(place, out)? else {
        return Ok(End::Refusal);
    };
    let name = place.file.display();
    writeln!(out, "{name} is the file that its description describes, read on {}.", description.date)?;
    let report = inside(profiles, &description.chip, flash);
    if report.chip.is_none() {
        writeln!(out, "It is from a kind of reader that inkswitch does not know.")?;
    }
    say::report(&report, "What is in it fits no reader that inkswitch knows, because", out)?;
    Ok(End::Success)
}
