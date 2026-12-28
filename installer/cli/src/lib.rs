//! The installer's command line. The commands are in `specs/001-boot-menu/contracts/installer-cli.md`.

mod backup;
mod esptool;
mod ports;
mod say;

use std::io::{self, Write};
use std::path::PathBuf;

use inkswitch_core::{check, Answers, Operation, Profile, ProfileError, Refusal, Report, Step};

pub use esptool::{arguments, Run, COMMANDS};
pub use ports::{list, Port};

use backup::Place;
use esptool::{Esptool, Problem};

const USAGE: &str = "\
usage: inkswitch check [--port <port>] [--esptool <file>]
       inkswitch check --backup <file>
       inkswitch backup <file> [--port <port>] [--esptool <file>]

  check    Looks at the reader that is connected and says what is on it. Writes nothing to it.
           With --backup: looks at a file that backup made. Needs no reader.
  backup   Reads the reader's whole flash into a file and compares it with the chip. Writes nothing to the reader.
";

/// How a command ended, as the contract numbers it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// It did what it says.
    Success = 0,
    /// Something did not work.
    Failure = 1,
    /// The reader, or what is there to talk to it, is not one to write with.
    Refusal = 2,
}

/// Every profile that this program was built with.
///
/// # Errors
/// If one of them cannot be read.
pub fn profiles() -> Result<Vec<Profile>, ProfileError> {
    let files: &[(&str, &str)] = &include!(concat!(env!("OUT_DIR"), "/profiles.rs"));
    files.iter().map(|(profile, table)| Profile::parse(profile, table)).collect()
}

#[derive(Default)]
struct Options<'a> {
    port: Option<&'a str>,
    esptool: Option<&'a str>,
    backup: Option<&'a str>,
    file: Option<&'a str>,
}

/// `None` for anything that is not understood, and for an option that is there twice.
fn options<'a>(mut args: impl Iterator<Item = &'a str>) -> Option<Options<'a>> {
    let mut options = Options::default();
    while let Some(arg) = args.next() {
        let place = match arg {
            "--port" => &mut options.port,
            "--esptool" => &mut options.esptool,
            "--backup" => &mut options.backup,
            _ if arg.starts_with('-') => return None,
            _ => &mut options.file,
        };
        let value = if arg.starts_with('-') { args.next()? } else { arg };
        if place.replace(value).is_some() {
            return None;
        }
    }
    Some(options)
}

/// Runs one command. `ports` are those that the system lists.
///
/// # Errors
/// Only if `out` cannot be written to, or the current folder is gone.
pub fn run(args: &[String], ports: &[Port], out: &mut dyn Write) -> io::Result<End> {
    let mut args = args.iter().map(String::as_str);
    let command = args.next();
    let options = options(args);
    let profiles = match profiles() {
        Ok(profiles) => profiles,
        Err(e) => {
            writeln!(out, "{e}")?;
            return Ok(End::Failure);
        }
    };
    let (wanted, program, target) = match (command, options) {
        (Some("check"), Some(Options { port: None, esptool: None, backup: Some(file), file: None })) => {
            return backup::check(&Place::of(file)?, &profiles, out);
        }
        (Some("check"), Some(Options { port, esptool, backup: None, file: None })) => (port, esptool, None),
        (Some("backup"), Some(Options { port, esptool, backup: None, file: Some(file) })) => {
            let place = Place::of(file)?;
            if !place.is_free(out)? {
                return Ok(End::Refusal);
            }
            (port, esptool, Some(place))
        }
        _ => {
            write!(out, "{USAGE}")?;
            return Ok(End::Failure);
        }
    };
    let port = match ports::choose(ports, wanted, &profiles) {
        Ok(port) => port,
        Err(reason) => {
            say::no_port(&reason, &profiles, out)?;
            return Ok(End::Refusal);
        }
    };
    let esptool = match Esptool::find(PathBuf::from(program.unwrap_or("esptool")), port) {
        Ok(esptool) => esptool,
        Err(problem) => {
            writeln!(out, "{problem}")?;
            let refused = matches!(problem, Problem::Missing(_) | Problem::TooOld(_));
            return Ok(if refused { End::Refusal } else { End::Failure });
        }
    };
    match target {
        Some(place) => backup::make(&esptool, port, &profiles, &place, out),
        None => look(&esptool, port, &profiles, out),
    }
}

fn look(esptool: &Esptool, port: &Port, profiles: &[Profile], out: &mut dyn Write) -> io::Result<End> {
    writeln!(out, "Looking at the reader on {}. Nothing is written to it.", port.name)?;
    writeln!(out, "Its screen stays as it is for about a minute. It restarts at the end.")?;
    let asked = ask(esptool, profiles, out);
    // Whatever happened before: a reader that stays in download mode looks broken to its owner.
    let restarted = esptool.restart();
    let Asked { report, problem, .. } = asked?;

    say::report(&report, "inkswitch writes nothing to this reader, because", out)?;
    if let (false, Some(problem)) = (report.refusals.is_empty(), problem) {
        writeln!(out, "esptool said: {problem}")?;
    }
    if report.refusals.contains(&Refusal::NoAnswer) {
        say::download_mode(profiles.iter().filter(|p| p.usb == port.usb), out)?;
    }
    say::restarted(&restarted, out)?;
    Ok(match (report.refusals.is_empty(), restarted) {
        (false, _) => End::Refusal,
        (true, Err(_)) => End::Failure,
        (true, Ok(())) => End::Success,
    })
}

struct Asked {
    report: Report,
    answers: Answers,
    /// The last one that esptool had.
    problem: Option<Problem>,
}

/// Asks the reader what the core wants to know. Leaves it in download mode.
fn ask(esptool: &Esptool, profiles: &[Profile], out: &mut dyn Write) -> io::Result<Asked> {
    let mut answers = Answers::default();
    let mut problem = None;
    let mut keep = |p: Problem| problem = Some(p);
    loop {
        let operation = match check(profiles, &answers) {
            Step::Done(report) => {
                writeln!(out, "\n")?;
                return Ok(Asked { report: *report, answers, problem });
            }
            Step::Ask(operation) => operation,
        };
        write!(out, ".")?;
        out.flush()?;
        match operation {
            Operation::SecurityInfo => answers.security(esptool.security_info().map_err(&mut keep).ok()),
            Operation::FlashId => answers.flash_id(esptool.flash_id().map_err(&mut keep).ok()),
            Operation::ReadFuse(r) => answers.fuse(r, esptool.fuse(r).map_err(&mut keep).ok()),
            Operation::ReadFlash(r) => answers.flash(r, esptool.flash(r).map_err(&mut keep).ok()),
        }
    }
}
