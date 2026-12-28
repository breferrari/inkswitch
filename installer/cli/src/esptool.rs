//! The only way to a reader, and the only place that starts a program.
//!
//! esptool gets nothing but the port, the path of a file made here, and numbers that the core made.

use std::cell::Cell;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use std::{env, fmt, fs, io, process, thread};

use inkswitch_core::{FlashId, FlashRange, FuseRegister, Operation, SecurityInfo};

use crate::Port;

/// Every command of esptool that this program may start. Only the last one, which comes with `install`, can write.
pub const COMMANDS: &[&str] = &[
    "version",
    "get-security-info",
    "flash-id",
    "read-mem",
    "read-flash",
    "verify-flash",
    #[cfg(feature = "install")]
    "write-flash",
];

/// With another value than keep, esptool changes a loader's header before it writes or compares it, and then the hash in
/// the loader no longer fits.
pub(crate) const KEEP: [&str; 6] = ["--flash-mode", "keep", "--flash-freq", "keep", "--flash-size", "keep"];

const OLDEST: (u32, u32) = (5, 7);

/// One start of esptool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Run<'a> {
    /// Which version it is. Talks to no reader.
    Version,
    /// One question of the core. `file` is where a range of the flash goes.
    Ask(Operation, &'a Path),
    /// Compares a file with the flash from an offset on. The chip makes the MD5 of its side.
    Compare(u32, &'a Path),
    /// Writes a file to the flash from an offset on. esptool erases the sectors that the file fills, and no other: that
    /// holds with its stub on the chip, so there is never a `--no-stub`.
    #[cfg(feature = "install")]
    Write(u32, &'a Path),
    /// Ends download mode. The command is one that reads: esptool resets the reader after it.
    Restart,
}

/// The whole argument list. After each start but the last esptool's stub keeps running on the chip, and with `reset` off a
/// start goes on with it. So nothing resets the chip in between: a reset can end in a firmware, and none may run between
/// two writes. A plain `no-reset` would end the stub with a reset by software.
#[must_use]
pub fn arguments(port: &Port, reset: bool, run: Run) -> Vec<OsString> {
    let after = match run {
        Run::Version => return vec!["version".into()],
        Run::Ask(..) | Run::Compare(..) => "no-reset-stub",
        #[cfg(feature = "install")]
        Run::Write(..) => "no-reset-stub",
        Run::Restart => "hard-reset",
    };
    let mut args: Vec<OsString> = ["--chip", "auto", "--port", &port.name].map(Into::into).to_vec();
    let before = if reset { "default-reset" } else { "no-reset" };
    args.extend(["--before", before, "--after", after].map(Into::into));
    match run {
        Run::Ask(Operation::SecurityInfo, _) => args.push("get-security-info".into()),
        Run::Ask(Operation::ReadFuse(r), _) => {
            args.extend(["read-mem".into(), format!("{:#010x}", r.address()).into()]);
        }
        Run::Ask(Operation::ReadFlash(r), file) => {
            let numbers = [r.offset(), r.length()].map(|n| format!("{n:#x}").into());
            args.push("read-flash".into());
            args.extend(numbers);
            args.push(file.into());
        }
        Run::Compare(offset, file) => args.extend(with_file("verify-flash", offset, file)),
        #[cfg(feature = "install")]
        Run::Write(offset, file) => args.extend(with_file("write-flash", offset, file)),
        Run::Version | Run::Restart | Run::Ask(Operation::FlashId, _) => args.push("flash-id".into()),
    }
    args
}

fn with_file(command: &str, offset: u32, file: &Path) -> Vec<OsString> {
    let mut args = vec![command.into()];
    args.extend(KEEP.map(Into::into));
    args.extend([format!("{offset:#x}").into(), file.into()]);
    args
}

/// Why esptool gave no answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Problem {
    /// It cannot be started.
    Missing(String),
    /// The version it gives.
    TooOld(String),
    /// Its last line, or what is wrong with its answer.
    Failed(String),
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (major, minor) = OLDEST;
        match self {
            Self::Missing(why) => {
                write!(f, "esptool cannot be started ({why}). Install version {major}.{minor} or later, or name it with --esptool.")
            }
            Self::TooOld(version) => write!(f, "this is esptool {version}. It has to be {major}.{minor} or later."),
            Self::Failed(why) => f.write_str(why),
        }
    }
}

impl From<io::Error> for Problem {
    fn from(e: io::Error) -> Self {
        failed(e)
    }
}

pub(crate) struct Esptool<'a> {
    program: PathBuf,
    version: String,
    port: &'a Port,
    folder: PathBuf,
    /// Whether an earlier start left the reader in download mode.
    there: Cell<bool>,
}

impl Drop for Esptool<'_> {
    fn drop(&mut self) {
        // It holds pieces of the reader's flash. If it cannot be removed, the system's own clean-up is left.
        let _ = fs::remove_dir_all(&self.folder);
    }
}

fn failed(why: impl fmt::Display) -> Problem {
    Problem::Failed(why.to_string())
}

/// The part of the first line that begins with `label`, behind it.
fn after<'a>(text: &'a str, label: &str) -> Result<&'a str, Problem> {
    let found = text.lines().find_map(|l| l.trim().strip_prefix(label));
    found.map(str::trim).ok_or_else(|| failed(format!("esptool's answer has no \"{label}\"")))
}

fn hex(text: &str) -> Result<u32, Problem> {
    let digits = text.split_whitespace().next().unwrap_or_default();
    u32::from_str_radix(digits.trim_start_matches("0x"), 16)
        .map_err(|_| failed(format!("esptool's answer has no number in \"{text}\"")))
}

impl<'a> Esptool<'a> {
    /// Also makes a folder of its own for the pieces of flash that esptool reads.
    pub(crate) fn find(program: PathBuf, port: &'a Port) -> Result<Self, Problem> {
        if !program.file_stem().is_some_and(|n| n == "esptool") {
            return Err(Problem::Missing(format!("{} is not named esptool", program.display())));
        }
        static FOLDERS: AtomicU32 = AtomicU32::new(0);
        let number = FOLDERS.fetch_add(1, Ordering::Relaxed);
        let folder = env::temp_dir().join(format!("inkswitch-{}-{number}", process::id()));
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
        builder.create(&folder)?;
        let mut esptool = Self { program, version: String::new(), port, folder, there: Cell::new(false) };

        let answer = esptool.start(Run::Version)?;
        // Before version 5 it was named esptool.py.
        let version = after(&answer, "esptool v").or_else(|_| after(&answer, "esptool.py v"))?;
        esptool.version = version.to_owned();
        let mut parts = version.split('.').map(str::parse::<u32>);
        match (parts.next(), parts.next()) {
            (Some(Ok(major)), Some(Ok(minor))) if (major, minor) >= OLDEST => Ok(esptool),
            _ => Err(Problem::TooOld(version.to_owned())),
        }
    }

    fn start(&self, run: Run) -> Result<String, Problem> {
        let output = self.command(run).output();
        self.answer(run, output)
    }

    fn command(&self, run: Run) -> Command {
        let mut command = Command::new(&self.program);
        command.args(arguments(self.port, !self.there.get(), run)).stdin(Stdio::null());
        command
    }

    /// For what takes long: calls `waiting` with the seconds so far. esptool shows its progress only in a terminal.
    fn start_long(&self, run: Run, waiting: &mut dyn FnMut(u64)) -> Result<String, Problem> {
        let mut command = self.command(run);
        let (done, finished) = mpsc::channel();
        let begun = Instant::now();
        thread::spawn(move || done.send(command.output()));
        loop {
            match finished.recv_timeout(Duration::from_secs(10)) {
                Ok(output) => return self.answer(run, output),
                Err(mpsc::RecvTimeoutError::Timeout) => waiting(begun.elapsed().as_secs()),
                Err(e) => return Err(failed(e)),
            }
        }
    }

    fn answer(&self, run: Run, output: io::Result<Output>) -> Result<String, Problem> {
        let output = output.map_err(|e| Problem::Missing(e.to_string()))?;
        let text = String::from_utf8_lossy(&output.stdout).into_owned();
        if output.status.success() {
            self.there.set(!matches!(run, Run::Version | Run::Restart));
            return Ok(text);
        }
        // esptool also prints the reader's MAC address, which is nobody's business here.
        let errors = String::from_utf8_lossy(&output.stderr);
        let mut lines = errors.lines().chain(text.lines()).map(str::trim).filter(|l| !l.contains("MAC"));
        let fatal = lines.clone().find(|l| l.contains("rror"));
        let line = fatal.or_else(|| lines.rfind(|l| !l.is_empty())).unwrap_or("nothing");
        Err(failed(line.chars().filter(|c| !c.is_control()).collect::<String>()))
    }

    /// Asks once more if the first time fails, and resets the reader for it. Not for the time between two writes.
    fn ask(&self, operation: Operation, file: &Path) -> Result<String, Problem> {
        let run = Run::Ask(operation, file);
        self.start(run).or_else(|_| {
            self.there.set(false);
            self.start(run)
        })
    }

    pub(crate) fn restart(&self) -> Result<(), Problem> {
        self.start(Run::Restart).map(|_| ())
    }

    pub(crate) fn security_info(&self) -> Result<SecurityInfo, Problem> {
        let text = self.ask(Operation::SecurityInfo, Path::new(""))?;
        let count = hex(after(&text, "SPI Boot Crypt Count (SPI_BOOT_CRYPT_CNT):")?)?;
        Ok(SecurityInfo {
            flags: hex(after(&text, "Flags:")?)?,
            crypt_count: u8::try_from(count).map_err(failed)?,
            chip_id: after(&text, "Chip ID:")?.parse().map_err(failed)?,
        })
    }

    /// The format is from esptool's source. ISW-7 is to save the answer of a reader.
    pub(crate) fn flash_id(&self) -> Result<FlashId, Problem> {
        let text = self.ask(Operation::FlashId, Path::new(""))?;
        let revision = after(&text, "Chip type:")?.split_once("(revision ").and_then(|(_, r)| r.split_once(')'));
        Ok(FlashId {
            manufacturer: u8::try_from(hex(after(&text, "Manufacturer:")?)?).map_err(failed)?,
            device: u16::try_from(hex(after(&text, "Device:")?)?).map_err(failed)?,
            revision: revision.map(|(r, _)| r.to_owned()).ok_or_else(|| failed("esptool names no chip revision"))?,
        })
    }

    pub(crate) fn fuse(&self, register: FuseRegister) -> Result<u32, Problem> {
        let text = self.ask(Operation::ReadFuse(register), Path::new(""))?;
        hex(after(&text, &format!("{:#010x} =", register.address()))?)
    }

    pub(crate) fn flash(&self, range: FlashRange) -> Result<Vec<u8>, Problem> {
        let file = self.folder.join(format!("{:x}", range.offset()));
        self.ask(Operation::ReadFlash(range), &file)?;
        Ok(fs::read(&file)?)
    }

    pub(crate) fn version(&self) -> &str {
        &self.version
    }

    /// For the description of a backup and nothing else. It is not to be shown.
    pub(crate) fn mac(&self) -> Result<String, Problem> {
        let text = self.ask(Operation::FlashId, Path::new(""))?;
        let mac = after(&text, "MAC:")?;
        let sound = mac.split(':').count() == 6 && mac.bytes().all(|b| b.is_ascii_hexdigit() || b == b':');
        if sound {
            Ok(mac.to_owned())
        } else {
            Err(failed("esptool's answer has no address of the reader"))
        }
    }

    pub(crate) fn whole_flash(
        &self,
        range: FlashRange,
        file: &Path,
        waiting: &mut dyn FnMut(u64),
    ) -> Result<(), Problem> {
        let run = Run::Ask(Operation::ReadFlash(range), file);
        let first = self.start_long(run, waiting);
        let done = first.or_else(|_| {
            self.there.set(false);
            self.start_long(run, waiting)
        });
        done.map(|_| ())
    }

    /// Not tried again: a difference stays one.
    pub(crate) fn compare(&self, file: &Path, waiting: &mut dyn FnMut(u64)) -> Result<(), Problem> {
        let text = self.start_long(Run::Compare(0, file), waiting)?;
        if text.contains("digest matched") {
            Ok(())
        } else {
            Err(failed("esptool did not say that the chip has the same MD5"))
        }
    }
    /// Whether the flash holds these bytes. Not for the owner's data: esptool gets them as a file in the temporary folder.
    #[cfg(feature = "install")]
    pub(crate) fn holds(&self, offset: u32, bytes: &[u8], waiting: &mut dyn FnMut(u64)) -> Result<bool, Problem> {
        self.holds_file(offset, &self.piece(offset, bytes)?, waiting)
    }

    /// Whether the flash holds what is in this file. A question that fails is asked once more, without a reset. A
    /// difference is an answer.
    #[cfg(feature = "install")]
    pub(crate) fn holds_file(&self, offset: u32, file: &Path, waiting: &mut dyn FnMut(u64)) -> Result<bool, Problem> {
        let mut once = || match self.start_long(Run::Compare(offset, file), waiting) {
            Ok(text) if text.contains("digest matched") => Ok(true),
            Err(Problem::Failed(why)) if why.contains("Verification failed") => Ok(false),
            Ok(_) => Err(failed("esptool did not say whether the chip has the same MD5")),
            Err(problem) => Err(problem),
        };
        once().or_else(|_| once())
    }

    /// Not for the owner's data, like [`Esptool::holds`].
    #[cfg(feature = "install")]
    pub(crate) fn write(&self, offset: u32, bytes: &[u8], waiting: &mut dyn FnMut(u64)) -> Result<(), Problem> {
        self.write_file(offset, &self.piece(offset, bytes)?, waiting)
    }

    /// Started once and never again: after a failure nobody knows what the flash holds until it is compared.
    #[cfg(feature = "install")]
    pub(crate) fn write_file(&self, offset: u32, file: &Path, waiting: &mut dyn FnMut(u64)) -> Result<(), Problem> {
        self.start_long(Run::Write(offset, file), waiting).map(|_| ())
    }

    #[cfg(feature = "install")]
    fn piece(&self, offset: u32, bytes: &[u8]) -> Result<PathBuf, Problem> {
        let file = self.folder.join(format!("{offset:x}.piece"));
        fs::write(&file, bytes)?;
        Ok(file)
    }
}
