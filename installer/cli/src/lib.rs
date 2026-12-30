//! The installer's command line. The commands are in `specs/001-boot-menu/contracts/installer-cli.md`.

mod backup;
mod esptool;
mod files;
// What only an untried command asks for.
#[cfg_attr(not(feature = "untried"), allow(dead_code))]
mod known;
mod pieces;
mod ports;
mod say;
// The commands that a build does not offer are left out of the program. What they share with the others stays.
#[cfg_attr(not(feature = "untried"), allow(dead_code))]
mod write;

use std::io::{self, BufRead, Write};
use std::path::PathBuf;

use inkswitch_core::{check, Answers, Operation, Profile, Refusal, Report, Step};

pub use esptool::{arguments, Run, COMMANDS};
pub use known::profiles;
pub use ports::{list, Port};

use backup::Place;
use esptool::{Esptool, Problem};
use pieces::Pieces;

const USAGE: &str = "\
usage: inkswitch check [--port <port>] [--esptool <file>]
       inkswitch check --backup <file>
       inkswitch backup <file> [--port <port>] [--esptool <file>]
       inkswitch install --backup <file> --build <folder> [--name <name>]... [--port <port>] [--esptool <file>]
       inkswitch add <image> --backup <new file> [--name <name>] [--slot <1 or 2>] [--port <port>] [--esptool <file>]
       inkswitch update --build <folder> --backup <new file> [--port <port>] [--esptool <file>]
       inkswitch restore <file> [--port <port>] [--esptool <file>]

  check    Looks at the reader that is connected and says what is on it. Writes nothing to it.
           With --backup: looks at a file that backup made. Needs no reader.
  backup   Reads the reader's whole flash into a file and compares it with the chip. Writes nothing to the reader.
  install  Writes inkswitch to the reader, after a typed yes.
           The folder has bootloader.bin and inkswitch_menu.bin. A name for each firmware, or it asks.
  add      Writes a firmware's released image beside another one, after a typed yes: into the slot that is not
           chosen, or the one without a whole firmware.
           Makes a full backup into the new file first.
  update   Writes the loader and the menu app of another build of inkswitch, after a typed yes. The firmwares,
           their settings and the names stay. The folder has bootloader.bin and inkswitch_menu.bin.
           Makes a full backup into the new file first.
  restore  Writes a whole backup back to the reader that it is from, after a typed yes.
";

const USAGE_UNTRIED: &str = "
       inkswitch setup --backup <new file> --build <folder> --first <keep or file> --second <keep or file>
                       [--first-name <name>] [--second-name <name>] [--start <1 or 2>] [--port <port>] [--esptool <file>]
       inkswitch remove --keep <1 or 2> --backup <new file> --originals <file> [--port <port>] [--esptool <file>]
       inkswitch restore <file> --other-reader --backup <new file> [--port <port>] [--esptool <file>]

  setup    Sets up both slots at once, on a reader with or without inkswitch, after a typed yes: each keeps what is
           there, or gets a firmware from a file, which is an app image or a maker's full package.
           Makes a full backup into the new file first. The folder has bootloader.bin and inkswitch_menu.bin.
  remove   Takes inkswitch off the reader and keeps the firmware in the first or the second slot, after a typed yes.
           Makes a full backup into the new file first. The originals are the file beside the backup from before the
           install that ends in .originals.
  restore --other-reader
           Writes a backup to another reader of the same model. Makes a full backup of that one into the new file
           first.
";

/// Whether this build offers the command. A write is offered once it worked on a reader and the maintainer said yes. The
/// feature `untried` offers the others too. The arms of `run` hold the same, so that a mistake here reaches no write.
fn offered(command: Option<&str>, other_reader: bool) -> bool {
    cfg!(feature = "untried") || !other_reader && !matches!(command, Some("remove"))
}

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

#[derive(Default)]
struct Options<'a> {
    port: Option<&'a str>,
    esptool: Option<&'a str>,
    backup: Option<&'a str>,
    file: Option<&'a str>,
    build: Option<&'a str>,
    names: Vec<&'a str>,
    keep: Option<&'a str>,
    originals: Option<&'a str>,
    slot: Option<&'a str>,
    other_reader: bool,
    both: write::setup::Options<'a>,
}

/// `None` for anything that is not understood, and for an option that is there twice.
fn options<'a>(mut args: impl Iterator<Item = &'a str>) -> Option<Options<'a>> {
    let mut options = Options::default();
    while let Some(arg) = args.next() {
        let place = match arg {
            "--port" => &mut options.port,
            "--esptool" => &mut options.esptool,
            "--backup" => &mut options.backup,
            "--build" => &mut options.build,
            "--keep" => &mut options.keep,
            "--originals" => &mut options.originals,
            "--slot" => &mut options.slot,
            "--first" => &mut options.both.first,
            "--second" => &mut options.both.second,
            "--first-name" => &mut options.both.first_name,
            "--second-name" => &mut options.both.second_name,
            "--start" => &mut options.both.start,
            "--other-reader" if !options.other_reader => {
                options.other_reader = true;
                continue;
            }
            "--name" => {
                options.names.push(args.next()?);
                continue;
            }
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

/// What a command needs beside a reader.
enum Task {
    Look,
    Backup(Place),
    Write(write::Task),
}

/// Runs one command. `ports` are those that the system lists, and `input` is what the owner types.
///
/// # Errors
/// Only if `out` cannot be written to, or the current folder is gone.
pub fn run(args: &[String], ports: &[Port], input: &mut dyn BufRead, out: &mut dyn Write) -> io::Result<End> {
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
    let Some(Options {
        port: wanted,
        esptool: program,
        backup,
        file,
        build,
        names,
        keep,
        originals,
        slot,
        other_reader,
        both,
    }) = options
    else {
        return usage(out);
    };
    let is_setup = cfg!(feature = "untried") && command == Some("setup");
    if other_reader && command != Some("restore") || both != write::setup::Options::default() && !is_setup {
        return usage(out);
    }
    if !offered(command, other_reader) {
        return not_yet(command.unwrap_or_default(), other_reader, out);
    }
    let task = match (command, backup, file, build, names.as_slice(), (keep, originals, slot)) {
        (Some("check"), Some(file), None, None, [], (None, None, None)) if wanted.or(program).is_none() => {
            return backup::check(&Place::of(file)?, &profiles, out);
        }
        (Some("check"), None, None, None, [], (None, None, None)) => Task::Look,
        (Some("backup"), None, Some(file), None, [], (None, None, None)) => {
            let place = Place::of(file)?;
            if !place.is_free(out)? {
                return Ok(End::Refusal);
            }
            Task::Backup(place)
        }
        (Some("install"), Some(file), None, Some(build), names, (None, None, None)) => {
            match write::install::prepare(file, build, names, out)? {
                Some(ready) => Task::Write(write::Task::Install(Box::new(ready))),
                None => return Ok(End::Refusal),
            }
        }
        (Some("update"), Some(file), None, Some(build), [], (None, None, None)) => {
            match write::update::prepare(file, build, out)? {
                Some(ready) => Task::Write(write::Task::Update(Box::new(ready))),
                None => return Ok(End::Refusal),
            }
        }
        (Some("restore"), own, Some(file), None, [], (None, None, None))
            if own.is_some() == other_reader && (cfg!(feature = "untried") || !other_reader) =>
        {
            match write::restore::prepare(file, own, out)? {
                Some(ready) => Task::Write(write::Task::Restore(Box::new(ready))),
                None => return Ok(End::Refusal),
            }
        }
        #[cfg(feature = "untried")]
        (Some("remove"), Some(file), None, None, [], (Some(keep @ ("1" | "2")), Some(originals), None)) => {
            match write::remove::prepare(file, originals, u8::from(keep == "2"), out)? {
                Some(ready) => Task::Write(write::Task::Remove(Box::new(ready))),
                None => return Ok(End::Refusal),
            }
        }
        #[cfg(feature = "untried")]
        (Some("setup"), Some(backup), None, Some(build), [], (None, None, None)) => {
            let (Some(first), Some(second), None | Some("1" | "2")) = (both.first, both.second, both.start) else {
                return usage(out);
            };
            let wanted = [(first, both.first_name), (second, both.second_name)];
            let start = both.start.map(|s| u8::from(s == "2"));
            match write::setup::prepare(backup, build, wanted, start, out)? {
                Some(ready) => Task::Write(write::Task::Setup(Box::new(ready))),
                None => return Ok(End::Refusal),
            }
        }
        (Some("add"), Some(backup), Some(file), None, [] | [_], (None, None, None | Some("1" | "2"))) => {
            let slot = slot.map(|s| u8::from(s == "2"));
            match write::add::prepare(backup, file, names.first().copied(), slot, out)? {
                Some(ready) => Task::Write(write::Task::Add(Box::new(ready))),
                None => return Ok(End::Refusal),
            }
        }
        _ => return usage(out),
    };
    let port = match ports::choose(ports, wanted, &profiles) {
        Ok(port) => port,
        Err(reason) => {
            say::no_port(&reason, &profiles, out)?;
            return Ok(End::Refusal);
        }
    };
    let beside: Option<Result<Pieces, String>> = match &task {
        Task::Write(task) => task.backup().map(Pieces::beside),
        _ => None,
    };
    let pieces = match beside {
        Some(Err(why)) => {
            writeln!(out, "{why}.\nNothing was written to the reader.")?;
            return Ok(End::Refusal);
        }
        Some(Ok(pieces)) => Ok(pieces),
        None => Pieces::temporary().map_err(Problem::from),
    };
    let program = PathBuf::from(program.unwrap_or("esptool"));
    let esptool = match pieces.and_then(|pieces| Esptool::find(program, port, pieces)) {
        Ok(esptool) => esptool,
        Err(problem) => {
            writeln!(out, "{problem}")?;
            let refused = matches!(problem, Problem::Missing(_) | Problem::TooOld(_));
            return Ok(if refused { End::Refusal } else { End::Failure });
        }
    };
    match task {
        Task::Backup(place) => backup::make(&esptool, port, &profiles, &place, out),
        Task::Look => look(&esptool, port, &profiles, out),
        Task::Write(task) => {
            write::run(&task, write::Reader { esptool: &esptool, port, profiles: &profiles }, input, out)
        }
    }
}

/// The menu app and the documents name commands that this build does not offer. Who types one is told that it exists.
fn not_yet(command: &str, other_reader: bool, out: &mut dyn Write) -> io::Result<End> {
    let option = if other_reader { " --other-reader" } else { "" };
    writeln!(
        out,
        "`inkswitch {command}{option}` is not in this build yet. It writes to a reader, and is still being tried."
    )?;
    writeln!(out, "CONTRIBUTING.md says how to build it: {}", env!("CARGO_PKG_REPOSITORY"))?;
    writeln!(out, "Nothing was written to the reader.")?;
    Ok(End::Refusal)
}

fn usage(out: &mut dyn Write) -> io::Result<End> {
    write!(out, "{USAGE}")?;
    if cfg!(feature = "untried") {
        write!(out, "{USAGE_UNTRIED}")?;
    }
    Ok(End::Failure)
}

fn look(esptool: &Esptool, port: &Port, profiles: &[Profile], out: &mut dyn Write) -> io::Result<End> {
    writeln!(out, "Looking at the reader on {}. Nothing is written to it.", port.name)?;
    writeln!(out, "Its screen stays as it is. It restarts at the end.")?;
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
