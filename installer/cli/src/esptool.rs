//! The only way to a reader, and the only place that starts a program.
//!
//! esptool gets nothing but the port, the path of a file made here, and numbers that the core made.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::{env, fmt, fs, process};

use inkswitch_core::{FlashId, FlashRange, FuseRegister, Operation, SecurityInfo};

use crate::Port;

/// Every command of esptool that this program may start. None of them can write.
pub const COMMANDS: [&str; 5] = ["version", "get-security-info", "flash-id", "read-mem", "read-flash"];

const OLDEST: (u32, u32) = (5, 7);

/// One start of esptool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Run<'a> {
    /// Which version it is. Talks to no reader.
    Version,
    /// One question of the core. `file` is where a range of the flash goes.
    Ask(Operation, &'a Path),
    /// Ends download mode. The command is one that reads: esptool resets the reader after it.
    Restart,
}

/// The whole argument list. After each question the reader stays in download mode, so that no firmware runs in between.
#[must_use]
pub fn arguments(port: &Port, run: Run) -> Vec<OsString> {
    let after = match run {
        Run::Version => return vec!["version".into()],
        Run::Ask(..) => "no-reset",
        Run::Restart => "hard-reset",
    };
    let mut args: Vec<OsString> = ["--chip", "auto", "--port", &port.name].map(Into::into).to_vec();
    args.extend(["--before", "default-reset", "--after", after].map(Into::into));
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
        Run::Version | Run::Restart | Run::Ask(Operation::FlashId, _) => args.push("flash-id".into()),
    }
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

pub(crate) struct Esptool<'a> {
    program: PathBuf,
    port: &'a Port,
    folder: PathBuf,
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
        fs::create_dir(&folder).map_err(failed)?;
        let esptool = Self { program, port, folder };

        let answer = esptool.start(Run::Version)?;
        let version = after(&answer, "esptool v")?;
        let mut parts = version.split('.').map(str::parse::<u32>);
        match (parts.next(), parts.next()) {
            (Some(Ok(major)), Some(Ok(minor))) if (major, minor) >= OLDEST => Ok(esptool),
            _ => Err(Problem::TooOld(version.to_owned())),
        }
    }

    fn start(&self, run: Run) -> Result<String, Problem> {
        let mut command = Command::new(&self.program);
        command.args(arguments(self.port, run)).stdin(Stdio::null());
        let output = command.output().map_err(|e| Problem::Missing(e.to_string()))?;
        let text = String::from_utf8_lossy(&output.stdout).into_owned();
        if output.status.success() {
            return Ok(text);
        }
        // esptool also prints the reader's MAC address, which is nobody's business here.
        let errors = String::from_utf8_lossy(&output.stderr);
        let mut lines = errors.lines().chain(text.lines()).map(str::trim).filter(|l| !l.contains("MAC"));
        let fatal = lines.clone().find(|l| l.contains("rror"));
        let line = fatal.or_else(|| lines.rfind(|l| !l.is_empty())).unwrap_or("nothing");
        Err(failed(line.chars().filter(|c| !c.is_control()).collect::<String>()))
    }

    /// Asks once more if the first time fails. Reading twice changes nothing on the reader.
    fn ask(&self, operation: Operation, file: &Path) -> Result<String, Problem> {
        let run = Run::Ask(operation, file);
        self.start(run).or_else(|_| self.start(run))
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
        fs::read(&file).map_err(failed)
    }
}
