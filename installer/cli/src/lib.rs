//! The installer's command line. The commands are in `specs/001-boot-menu/contracts/installer-cli.md`.

mod esptool;
mod ports;
mod say;

use std::io::{self, Write};
use std::path::PathBuf;

use inkswitch_core::{check, Answers, Operation, Profile, ProfileError, Refusal, Step};

pub use esptool::{arguments, Run, COMMANDS};
pub use ports::{list, Port};

use esptool::{Esptool, Problem};

const USAGE: &str = "\
usage: inkswitch check [--port <port>] [--esptool <file>]

  check    Looks at the reader that is connected and says what is on it. Writes nothing.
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

/// Runs one command. `ports` are those that the system lists.
///
/// # Errors
/// Only if `out` cannot be written to.
pub fn run(args: &[String], ports: &[Port], out: &mut dyn Write) -> io::Result<End> {
    let mut args = args.iter().map(String::as_str);
    if args.next() != Some("check") {
        write!(out, "{USAGE}")?;
        return Ok(End::Failure);
    }
    let (mut port, mut program) = (None, PathBuf::from("esptool"));
    while let Some(option) = args.next() {
        match (option, args.next()) {
            ("--port", Some(name)) => port = Some(name),
            ("--esptool", Some(file)) => program = PathBuf::from(file),
            ("--backup", _) => {
                writeln!(out, "check --backup is not built yet.")?;
                return Ok(End::Failure);
            }
            _ => {
                write!(out, "{USAGE}")?;
                return Ok(End::Failure);
            }
        }
    }
    let profiles = match profiles() {
        Ok(profiles) => profiles,
        Err(e) => {
            writeln!(out, "{e}")?;
            return Ok(End::Failure);
        }
    };
    let port = match ports::choose(ports, port, &profiles) {
        Ok(port) => port,
        Err(reason) => {
            say::no_port(&reason, &profiles, out)?;
            return Ok(End::Refusal);
        }
    };
    let esptool = match Esptool::find(program, port) {
        Ok(esptool) => esptool,
        Err(problem) => {
            writeln!(out, "{problem}")?;
            let refused = matches!(problem, Problem::Missing(_) | Problem::TooOld(_));
            return Ok(if refused { End::Refusal } else { End::Failure });
        }
    };
    look(&esptool, port, &profiles, out)
}

fn look(esptool: &Esptool, port: &Port, profiles: &[Profile], out: &mut dyn Write) -> io::Result<End> {
    writeln!(out, "Looking at the reader on {}. Nothing is written to it.", port.name)?;
    writeln!(out, "Its screen stays as it is for about a minute. It restarts at the end.")?;
    let asked = ask(esptool, profiles, out);
    // Whatever happened before: a reader that stays in download mode looks broken to its owner.
    let restarted = esptool.restart();
    let (report, last_problem) = asked?;

    writeln!(out)?;
    say::report(&report, out)?;
    if !report.refusals.is_empty() {
        if let Some(problem) = last_problem {
            writeln!(out, "esptool said: {problem}")?;
        }
    }
    if report.refusals.contains(&Refusal::NoAnswer) {
        say::download_mode(profiles.iter().filter(|p| p.usb == port.usb), out)?;
    }
    if let Err(problem) = &restarted {
        writeln!(out, "The reader could not be restarted ({problem}). Press its reset button.")?;
    } else {
        writeln!(out, "The reader was told to restart. If its screen stays as it is, press its reset button.")?;
    }
    Ok(match (report.refusals.is_empty(), restarted) {
        (false, _) => End::Refusal,
        (true, Err(_)) => End::Failure,
        (true, Ok(())) => End::Success,
    })
}

type Asked = (Box<inkswitch_core::Report>, Option<Problem>);

fn ask(esptool: &Esptool, profiles: &[Profile], out: &mut dyn Write) -> io::Result<Asked> {
    let mut answers = Answers::default();
    let mut last_problem = None;
    let mut keep = |problem: Problem| last_problem = Some(problem);
    loop {
        let operation = match check(profiles, &answers) {
            Step::Done(report) => {
                writeln!(out)?;
                return Ok((report, last_problem));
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
