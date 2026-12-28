//! Files beside a backup: for their owner only, and never over a file that is there.

use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) fn with_ending(file: &Path, ending: &str) -> PathBuf {
    let mut name = OsString::from(file);
    name.push(ending);
    name.into()
}

/// Links count as there, also those that lead nowhere.
pub(crate) fn there(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

/// A file that this run made. It goes away with this, whatever happens, unless it is kept.
/// Only [`Own::create`] makes one, so that a file of somebody else is never removed.
pub(crate) struct Own<'a> {
    path: &'a Path,
    pub(crate) file: File,
    keep: bool,
}

impl<'a> Own<'a> {
    pub(crate) fn create(path: &'a Path) -> io::Result<Self> {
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
pub(crate) fn write_whole(path: &Path, write: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<()> {
    let mut own = Own::create(path)?;
    write(&mut own.file)?;
    own.file.sync_all()?;
    own.keep = true;
    Ok(())
}

/// Makes a file that was not there, for its owner only from the first byte. Only Unix has such rights.
pub(crate) fn create(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)
}

/// Whether the system says that somebody beside the owner has the right to read it. Some disks do not keep the rights that
/// a file was made with. Access lists and the rights of the folder are not looked at.
#[cfg(unix)]
pub(crate) fn others_can_read(path: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    fs::metadata(path).is_ok_and(|found| found.mode() & 0o044 != 0)
}

/// Without such rights there is nothing to look at.
#[cfg(not(unix))]
pub(crate) fn others_can_read(_: &Path) -> bool {
    false
}

/// Fails if the new name exists by now. A plain rename would replace that file.
/// The folder is not synced: after a power cut the name may be gone, and the backup has to be made again.
pub(crate) fn give_name(from: &Path, to: &Path) -> io::Result<()> {
    match fs::hard_link(from, to) {
        Err(e) if e.kind() != io::ErrorKind::AlreadyExists && !there(to) => fs::rename(from, to), // no links on this disk
        linked => linked,
    }
}

/// The day of a time in UTC. Days are counted from 0000-03-01, so that a leap day ends its year.
pub(crate) fn date(time: SystemTime) -> String {
    let days = time.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() / 86_400) + 719_468;
    let (era, day) = (days / 146_097, days % 146_097);
    let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
    let day = day - (365 * year + year / 4 - year / 100);
    let month = (5 * day + 2) / 153;
    let (day, month) = (day - (153 * month + 2) / 5 + 1, if month < 10 { month + 3 } else { month - 9 });
    format!("{:04}-{month:02}-{day:02}", era * 400 + year + u64::from(month <= 2))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::io::Write;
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
