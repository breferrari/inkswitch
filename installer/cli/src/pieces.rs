//! The folder for the files that esptool gets, other than a backup: what it reads, and pieces of firmware.
//!
//! A piece can hold a password that is built into a firmware. So the pieces of a write lie beside the backup, which holds
//! more than they do, and the next run with that backup removes what a killed one left there.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::{env, process};

use crate::files::create;

/// The endings of the files here. A number in hex, the place in the flash, is before them.
const READ: &str = "read";
const PIECE: &str = "piece";
const LOCK: &str = "lock";

/// A folder that this run has for itself. Goes away with this, and so do its files.
pub(crate) struct Pieces {
    folder: PathBuf,
    /// Locked while this lives. The system frees it, also when the program is killed. It keeps two runs apart and not two
    /// esptools: one that outlives its killed run holds the port, which no second one gets.
    lock: Option<fs::File>,
}

impl Pieces {
    /// A new one in the temporary folder. For the few bytes that say what is on a reader, and never for a firmware.
    pub(crate) fn temporary() -> io::Result<Self> {
        static FOLDERS: AtomicU32 = AtomicU32::new(0);
        let number = FOLDERS.fetch_add(1, Ordering::Relaxed);
        let folder = env::temp_dir().join(format!("inkswitch-{}-{number}", process::id()));
        make(&folder)?;
        Ok(Self { folder, lock: None })
    }

    /// Where esptool puts what it reads from this place in the flash.
    pub(crate) fn to_read(&self, offset: u32) -> io::Result<PathBuf> {
        self.new_file(offset, READ, &[])
    }

    /// A file with these bytes, for this place in the flash.
    #[cfg(feature = "install")]
    pub(crate) fn piece(&self, offset: u32, bytes: &[u8]) -> io::Result<PathBuf> {
        self.new_file(offset, PIECE, bytes)
    }

    fn new_file(&self, offset: u32, ending: &str, bytes: &[u8]) -> io::Result<PathBuf> {
        let path = self.folder.join(format!("{offset:x}.{ending}"));
        match fs::remove_file(&path) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => create(&path)?.write_all(bytes)?,
        }
        Ok(path)
    }

    /// Removes the files with names from here, and nothing else.
    fn clear(&self) {
        for entry in fs::read_dir(&self.folder).into_iter().flatten().flatten() {
            if is_ours(&entry.path()) && entry.file_type().is_ok_and(|t| t.is_file()) {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
}

impl Drop for Pieces {
    fn drop(&mut self) {
        self.clear();
        if let Some(lock) = self.lock.take() {
            let _ = fs::remove_file(self.folder.join(LOCK));
            // Windows removes no folder while a file from it is open.
            drop(lock);
        }
        // Fails if something of somebody else is in it, and then it stays.
        let _ = fs::remove_dir(&self.folder);
    }
}

fn is_ours(path: &Path) -> bool {
    let number = path.file_stem().and_then(|s| s.to_str()).unwrap_or_default();
    let ending = path.extension().and_then(|e| e.to_str());
    u32::from_str_radix(number, 16).is_ok_and(|n| format!("{n:x}") == number) && matches!(ending, Some(READ | PIECE))
}

/// Makes a folder that was not there, for its owner only. Only Unix has such rights.
fn make(folder: &Path) -> io::Result<()> {
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(folder)
}

#[cfg(feature = "install")]
mod beside {
    use std::fs::{self, File, OpenOptions, TryLockError};
    use std::io;
    use std::path::Path;

    use super::{make, Pieces, LOCK};
    use crate::files::with_ending;

    const ELSEWHERE: &str =
        "Copy the backup, with all files beside it, into a folder of your own on this computer's disk";

    impl Pieces {
        /// The folder of this backup, which need not be there yet. The error is for the owner.
        ///
        /// Whoever can write to the folder can change a piece before esptool reads it, and its name can be foreseen. So it
        /// is looked at after it was made, too: some disks take the rights and do not have them.
        pub(crate) fn beside(backup: &Path) -> Result<Self, String> {
            // A link to a backup is another name for it, and has to give the same folder.
            let backup = fs::canonicalize(backup).unwrap_or_else(|_| backup.to_owned());
            let folder = with_ending(&backup, ".pieces");
            let fault = |why: String| format!("inkswitch needs {} for pieces of firmware, but {why}", folder.display());
            if backup.parent().is_some_and(everybody_writes) {
                return Err(fault(format!("everybody can change the folder it would be in. {ELSEWHERE}")));
            }
            let made = match make(&folder) {
                Ok(()) => true,
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => false,
                Err(e) => return Err(fault(format!("it cannot be made: {e}. {ELSEWHERE}"))),
            };
            match private(&folder, made).and_then(|()| lock(&folder.join(LOCK))) {
                Ok(lock) => {
                    let pieces = Self { folder, lock: Some(lock) };
                    pieces.clear();
                    Ok(pieces)
                }
                Err(why) => {
                    if made {
                        let _ = fs::remove_dir(&folder);
                    }
                    Err(fault(why))
                }
            }
        }
    }

    fn lock(path: &Path) -> Result<File, String> {
        const HELD: &str = "another run works with this backup. Wait until it ends";
        let mut options = OpenOptions::new();
        options.write(true).create(true).truncate(false);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let file = options.open(path).map_err(|e| format!("its lock cannot be made: {e}"))?;
        match file.try_lock() {
            // The run that had it may have removed it since it was opened here.
            Ok(()) if is_at(&file, path) => Ok(file),
            Ok(()) | Err(TryLockError::WouldBlock) => Err(HELD.to_owned()),
            Err(TryLockError::Error(e)) => {
                let _ = fs::remove_file(path);
                Err(format!("this disk gives no lock: {e}. {ELSEWHERE}"))
            }
        }
    }

    #[cfg(unix)]
    fn is_at(file: &File, path: &Path) -> bool {
        use std::os::unix::fs::MetadataExt;
        let number = |found: io::Result<fs::Metadata>| found.ok().map(|m| (m.dev(), m.ino()));
        number(file.metadata()).is_some_and(|open| number(fs::symlink_metadata(path)) == Some(open))
    }

    #[cfg(not(unix))]
    fn is_at(_: &File, path: &Path) -> bool {
        crate::files::there(path)
    }

    /// Whether the folder is one, and nobody else has a right to it.
    fn private(folder: &Path, made: bool) -> Result<(), String> {
        let found = fs::symlink_metadata(folder).map_err(|e| format!("it cannot be looked at: {e}"))?;
        if !found.is_dir() {
            return Err("something else has that name. Look what it is, and move it away".to_owned());
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if found.mode() & 0o077 != 0 {
                return Err(if made {
                    format!("this disk does not keep others out of it. {ELSEWHERE}")
                } else {
                    "others have rights to it. Look what is in it, and move it away".to_owned()
                });
            }
            if Some(found.uid()) != me() {
                return Err("it belongs to somebody else".to_owned());
            }
        }
        #[cfg(not(unix))]
        let _ = made;
        Ok(())
    }

    /// Who runs this: the owner of what it makes.
    #[cfg(unix)]
    fn me() -> Option<u32> {
        use std::os::unix::fs::MetadataExt;
        let mine = Pieces::temporary().ok()?;
        fs::symlink_metadata(&mine.folder).ok().map(|m| m.uid())
    }

    /// In such a folder anybody can put another one in the place of ours, unless only owners may move things there.
    /// One that only a group can write to is trusted as far as that group: whoever is in it can change the backup, too.
    #[cfg(unix)]
    fn everybody_writes(folder: &Path) -> bool {
        use std::os::unix::fs::MetadataExt;
        fs::metadata(folder).is_ok_and(|m| m.mode() & 0o1002 == 0o002)
    }

    #[cfg(not(unix))]
    fn everybody_writes(_: &Path) -> bool {
        false
    }

    #[cfg(all(test, unix))]
    #[allow(clippy::unwrap_used)]
    mod tests {
        use super::*;

        #[test]
        fn a_link_to_a_backup_gives_the_same_folder() {
            let place = Pieces::temporary().unwrap();
            let (file, link) = (place.folder.join("backup"), place.folder.join("link"));
            fs::write(&file, "").unwrap();
            std::os::unix::fs::symlink(&file, &link).unwrap();
            let first = Pieces::beside(&file).unwrap();
            assert!(Pieces::beside(&link).err().unwrap().contains("another run"));
            drop(first);
            drop(Pieces::beside(&link).unwrap());
            fs::remove_file(&link).unwrap();
            fs::remove_file(&file).unwrap();
        }

        /// The run before removes its lock file at its end. One who opened it until then has a lock on nothing.
        #[test]
        fn a_lock_whose_file_is_gone_is_none() {
            let place = Pieces::temporary().unwrap();
            let path = place.folder.join(LOCK);
            let file = lock(&path).unwrap();
            assert!(is_at(&file, &path));
            fs::remove_file(&path).unwrap();
            assert!(!is_at(&file, &path));
            let _newer = File::create(&path).unwrap();
            assert!(!is_at(&file, &path));
            fs::remove_file(&path).unwrap();
        }
    }
}
