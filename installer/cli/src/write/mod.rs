//! The commands that have a reader written to. The core decides what is written.

pub(crate) mod add;
mod build;
pub(crate) mod install;
mod own;
pub(crate) mod remove;
pub(crate) mod restore;
mod steps;
pub(crate) mod update;
mod words;

use std::fs::OpenOptions;
use std::io::{self, BufRead, Write};
use std::path::Path;
use std::time::SystemTime;

use inkswitch_core::Profile;

use crate::backup::Place;
use crate::esptool::Esptool;
use crate::files::{create, date, there, with_ending};
use crate::{say, End, Port};

/// What is known of firmwares that inkswitch met.
const FIRMWARES: &str = include_str!("../../../../profiles/firmwares.txt");

/// A command, with all that it needs beside a reader.
pub(crate) enum Task {
    #[cfg(feature = "install")]
    Install(Box<install::Ready>),
    Restore(Box<restore::Ready>),
    #[cfg(feature = "install")]
    Remove(Box<remove::Ready>),
    #[cfg(feature = "install")]
    Add(Box<add::Ready>),
    Update(Box<update::Ready>),
}

impl Task {
    /// The backup that its pieces of firmware lie beside. A restore has none: esptool gets the backup itself.
    pub(crate) fn backup(&self) -> Option<&Path> {
        let place = match self {
            #[cfg(feature = "install")]
            Self::Install(ready) => &ready.place,
            #[cfg(feature = "install")]
            Self::Remove(ready) => &ready.own.place,
            #[cfg(feature = "install")]
            Self::Add(ready) => &ready.own.place,
            Self::Update(ready) => &ready.own.place,
            Self::Restore(_) => return None,
        };
        Some(&place.file)
    }
}

/// The reader, and the profiles to know it by.
#[derive(Clone, Copy)]
pub(crate) struct Reader<'a> {
    pub(crate) esptool: &'a Esptool<'a>,
    pub(crate) port: &'a Port,
    pub(crate) profiles: &'a [Profile],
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

/// Runs the command, and ends it with a restart if one is safe.
pub(crate) fn run(task: &Task, reader: Reader, input: &mut dyn BufRead, out: &mut dyn Write) -> io::Result<End> {
    writeln!(out, "Looking at the reader on {}. Nothing is written before you type yes.", reader.port.name)?;
    writeln!(out, "Its screen stays as it is until the end.")?;
    let outcome = match task {
        #[cfg(feature = "install")]
        Task::Install(ready) => install::run(reader, ready, input, out),
        Task::Restore(ready) => restore::run(reader, ready, input, out),
        #[cfg(feature = "install")]
        Task::Remove(ready) => remove::run(reader, ready, input, out),
        #[cfg(feature = "install")]
        Task::Add(ready) => add::run(reader, ready, input, out),
        Task::Update(ready) => update::run(reader, ready, input, out),
    };
    if let Ok(Outcome::Stopped) = outcome {
        // No restart: a firmware that runs now may change otadata, and then the list of an install cannot go on. And after
        // a restore that was cut there may be nothing that starts.
        return Ok(End::Failure);
    }
    // Whatever happened before: a reader that stays in download mode looks broken to its owner.
    let restarted = reader.esptool.restart();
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

/// What the owner answers to the question. The core says whether it is a yes.
fn typed(input: &mut dyn BufRead, out: &mut dyn Write) -> io::Result<String> {
    write!(out, "Type yes to write to the reader: ")?;
    out.flush()?;
    let mut typed = String::new();
    input.read_line(&mut typed)?;
    writeln!(out)?;
    Ok(typed)
}

/// Shows that something that takes long still runs. A failure to print must not end a write.
fn waiting(out: &mut dyn Write) -> impl FnMut(u64) + '_ {
    |seconds| {
        let _ = writeln!(out, "  {seconds} seconds").and_then(|()| out.flush());
    }
}

/// Tells whoever finds the backup later, and the next run, what began from it. It has the date and the step, and nothing
/// about the reader.
fn note(place: &Place, ending: &str, step: &str) -> io::Result<()> {
    let path = with_ending(&place.file, ending);
    let mut file = if there(&path) { OpenOptions::new().append(true).open(&path)? } else { create(&path)? };
    writeln!(file, "{} {step}", date(SystemTime::now()))
}
