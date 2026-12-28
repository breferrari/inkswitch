//! `inkswitch backup`, and the check of a file that it made.

use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use inkswitch_core::backup::{Description, Hashes};
use inkswitch_core::{inside, Lock, Profile, Refusal};

use crate::esptool::{Esptool, Problem};
use crate::{ask, say, End, Port};

/// The names that belong to one backup.
pub(crate) struct Place {
    file: PathBuf,
    description: PathBuf,
    unchecked: PathBuf,
}

fn with_ending(file: &Path, ending: &str) -> PathBuf {
    let mut name = OsString::from(file);
    name.push(ending);
    name.into()
}

/// Links count as there, also those that lead nowhere.
fn there(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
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

/// A file that this run made. It goes away with this, whatever happens, unless it is kept.
/// Only [`Own::create`] makes one, so that a file of somebody else is never removed.
struct Own<'a> {
    path: &'a Path,
    file: File,
    keep: bool,
}

impl<'a> Own<'a> {
    fn create(path: &'a Path) -> io::Result<Self> {
        create(path).map(|file| Self { path, file, keep: false })
    }
}

impl Drop for Own<'_> {
    fn drop(&mut self) {
        if !self.keep {
            let _ = fs::remove_file(self.path);
        }
    }
}

/// The new file is there with all that `write` puts into it, or not at all.
fn write_whole(path: &Path, write: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<()> {
    let mut own = Own::create(path)?;
    write(&mut own.file)?;
    own.file.sync_all()?;
    own.keep = true;
    Ok(())
}

/// Makes a file that was not there, for its owner only from the first byte. Only Unix has such rights.
fn create(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)
}

/// Fails if the new name exists by now. A plain rename would replace that file.
/// The folder is not synced: after a power cut the name may be gone, and the backup has to be made again.
fn give_name(from: &Path, to: &Path) -> io::Result<()> {
    match fs::hard_link(from, to) {
        Err(e) if e.kind() != io::ErrorKind::AlreadyExists && !there(to) => fs::rename(from, to), // no links on this disk
        linked => linked,
    }
}

/// The day of a time in UTC. Days are counted from 0000-03-01, so that a leap day ends its year.
fn date(time: SystemTime) -> String {
    let days = time.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() / 86_400) + 719_468;
    let (era, day) = (days / 146_097, days % 146_097);
    let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
    let day = day - (365 * year + year / 4 - year / 100);
    let month = (5 * day + 2) / 153;
    let (day, month) = (day - (153 * month + 2) / 5 + 1, if month < 10 { month + 3 } else { month - 9 });
    format!("{:04}-{month:02}-{day:02}", era * 400 + year + u64::from(month <= 2))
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
    writeln!(out, "If this is interrupted, press the reader's reset button and delete {}.", place.unchecked.display())?;

    let read = read(esptool, port, profiles, place, out);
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
    if restarted.is_err() {
        // Last, because the owner has something to do.
        say::restarted(&restarted, out)?;
        return Ok(End::Failure);
    }
    Ok(end)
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
    out: &mut dyn Write,
) -> io::Result<Option<(Description, Own<'a>)>> {
    let asked = ask(esptool, profiles, out)?;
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

/// Needs no reader.
pub(crate) fn check(place: &Place, profiles: &[Profile], out: &mut dyn Write) -> io::Result<End> {
    let name = place.file.display();
    let text = match fs::read_to_string(&place.description) {
        Ok(text) => text,
        Err(e) => {
            writeln!(
                out,
                "{name} does not pass: its description {} cannot be read ({e}).",
                place.description.display()
            )?;
            return Ok(End::Refusal);
        }
    };
    let flash = match fs::read(&place.file) {
        Ok(flash) => flash,
        Err(e) => {
            writeln!(out, "{name} cannot be read ({e}).")?;
            return Ok(End::Refusal);
        }
    };
    let compared = Description::parse(&text).and_then(|d| d.compare(&Hashes::of(&flash)).map(|()| d));
    let description = match compared {
        Ok(description) => description,
        Err(fault) => {
            writeln!(out, "{name} does not pass: {fault}.")?;
            return Ok(End::Refusal);
        }
    };
    writeln!(out, "{name} is the file that its description describes, read on {}.", description.date)?;
    let report = inside(profiles, &description.chip, flash);
    if report.chip.is_none() {
        writeln!(out, "It is from a kind of reader that inkswitch does not know.")?;
    }
    say::report(&report, "What is in it fits no reader that inkswitch knows, because", out)?;
    Ok(End::Success)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn a_file_is_written_whole_or_not_at_all() {
        let folder = std::env::temp_dir().join(format!("inkswitch-whole-{}", std::process::id()));
        fs::create_dir(&folder).unwrap();
        let path = folder.join("description");
        let full = |file: &mut File| {
            file.write_all(b"half of")?;
            Err(io::ErrorKind::StorageFull.into())
        };
        assert_eq!(write_whole(&path, full).unwrap_err().kind(), io::ErrorKind::StorageFull);
        assert!(!there(&path));
        write_whole(&path, |file| file.write_all(b"all of it")).unwrap();
        // A file that was there is not ours to remove.
        assert_eq!(write_whole(&path, full).unwrap_err().kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&path).unwrap(), b"all of it");
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn days() {
        // From `date -u -r <seconds> +%F`.
        for (seconds, day) in [
            (0, "1970-01-01"),
            (951_782_399, "2000-02-28"),
            (951_782_400, "2000-02-29"),
            (951_868_800, "2000-03-01"),
            (1_798_415_999, "2026-12-27"),
            (1_798_416_000, "2026-12-28"),
            (4_107_542_400, "2100-03-01"),
        ] {
            assert_eq!(date(UNIX_EPOCH + Duration::from_secs(seconds)), day);
        }
    }
}
