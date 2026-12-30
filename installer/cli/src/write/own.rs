//! A change of a reader that has inkswitch: it begins with a backup of its own, and a later run goes on from that one.

use std::cell::OnceCell;
use std::fs;
use std::io::{self, BufRead, Write};

use inkswitch_core::backup::{BackupFault, CheckedBackup, Description};
use inkswitch_core::lead::{Found, Job, Lead, Stopped, Why};
use inkswitch_core::steps::Steps;

use crate::backup::{load, make_now, Place};
use crate::files::{there, with_ending};
use crate::write::steps::{say, Ended, Hands};
use crate::write::words::capital;
use crate::write::{note, originals, typed, Reader};
use crate::Asked;

/// A backup that passed, with what it says of itself.
pub(super) type Backup = (Description, CheckedBackup);

/// What sets one change apart from another.
pub(super) struct Change {
    /// The ending of the note beside the backup that it began from.
    pub(super) note: &'static str,
    /// As in "a removal begins".
    pub(super) a: &'static str,
    /// The last word of the note, once all is there.
    pub(super) done: &'static str,
    /// What an owner reads if it cannot be: the reason follows.
    pub(super) cannot: &'static str,
    /// What an owner reads if there is nothing left to write.
    pub(super) already: &'static str,
    /// What else than a write may have changed since the backup.
    pub(super) since: &'static str,
}

/// What a change writes, and with what.
pub(super) struct Writes<'a> {
    pub(super) hands: Hands<'a>,
    pub(super) job: &'a Job<'a>,
    pub(super) steps: &'a Steps,
    /// The original loader and table, to be saved before the first write, if inkswitch comes to the reader.
    pub(super) originals: Option<&'a [u8]>,
}

/// How it went. What was written is told by whoever began it.
pub(super) enum Went {
    Refused,
    Already,
    Done,
    Stopped(Stopped),
}

/// The backup that a change makes first, or made in an earlier run.
pub(super) struct Own {
    pub(super) place: Place,
    earlier: Option<Backup>,
    /// What this run made, if there was none.
    made: OnceCell<Backup>,
    /// All of the change was there when the last run ended.
    finished: bool,
    /// The note's last line says that a change begins: it was cut off, or it is not known how it ended.
    under_way: bool,
}

/// Reads a backup and checks it. `None` if it was told what is wrong with it.
pub(super) fn checked(place: &Place, out: &mut dyn Write) -> io::Result<Option<Backup>> {
    let Some((description, bytes)) = load(place, out)? else { return Ok(None) };
    passed(place, description, bytes, out)
}

fn passed(place: &Place, about: Description, bytes: Vec<u8>, out: &mut dyn Write) -> io::Result<Option<Backup>> {
    match CheckedBackup::new(&about, bytes) {
        Ok(backup) => Ok(Some((about, backup))),
        Err(fault) => {
            let fault: BackupFault = fault;
            writeln!(out, "{} does not pass: {fault}.", place.file.display())?;
            Ok(None)
        }
    }
}

impl Own {
    /// `file` is a new one, or that of an earlier run. `None` if it was told what is wrong with it.
    pub(super) fn prepare(file: &str, change: &Change, out: &mut dyn Write) -> io::Result<Option<Self>> {
        let place = Place::of(file)?;
        let note = with_ending(&place.file, change.note);
        // Without the note the file is somebody's backup, and a backup is never written over.
        if !there(&note) {
            return Ok(place.is_free(out)?.then_some(Self {
                place,
                earlier: None,
                made: OnceCell::new(),
                finished: false,
                under_way: false,
            }));
        }
        let Some(earlier) = checked(&place, out)? else { return Ok(None) };
        let text = fs::read_to_string(&note)?;
        let finished = text.trim_end().ends_with(&format!(" {}", change.done));
        let under_way = text.trim_end().ends_with(&begins(change));
        Ok(Some(Self { place, earlier: Some(earlier), made: OnceCell::new(), finished, under_way }))
    }

    pub(super) fn earlier(&self) -> Option<&Backup> {
        self.earlier.as_ref()
    }

    pub(super) fn under_way(&self) -> bool {
        self.under_way
    }

    /// Makes the backup, unless an earlier run did. `None` if it was told why there is none.
    pub(super) fn backup(&self, reader: Reader, asked: &Asked, out: &mut dyn Write) -> io::Result<Option<&Backup>> {
        if let Some(earlier) = &self.earlier {
            return Ok(Some(earlier));
        }
        writeln!(out, "First, a full backup of the reader as it is now. It takes some minutes.")?;
        let Reader { esptool, port, profiles } = reader;
        let Some((description, bytes)) = make_now(esptool, port, profiles, &self.place, asked, out)? else {
            return Ok(None);
        };
        Ok(passed(&self.place, description, bytes, out)?.map(|made| self.made.get_or_init(|| made)))
    }

    /// Says that the backup stays, if this run made it and nothing began from it.
    pub(super) fn stays(&self, out: &mut dyn Write) -> io::Result<()> {
        if self.earlier.is_none() {
            writeln!(out, "The backup stays. The next run needs a new name for its own.")?;
        }
        Ok(())
    }

    /// Writes the note that a change begins. `false` if it was told why it cannot be.
    pub(super) fn note_begin(&self, change: &Change, out: &mut dyn Write) -> io::Result<bool> {
        let noted = note(&self.place, change.note, &begins(change));
        if let Err(e) = &noted {
            writeln!(out, "The note beside the backup cannot be written: {e}.")?;
        }
        Ok(noted.is_ok())
    }

    /// Asks, and does the writes. `explain` says what they are, and gets what is on the reader now. `whole` is whether
    /// inkswitch is whole on the reader now.
    pub(super) fn carry_out(
        &self,
        &Writes { hands, job, steps, originals }: &Writes,
        change: &Change,
        whole: bool,
        explain: &dyn Fn(&Found, &mut dyn Write) -> io::Result<()>,
        input: &mut dyn BufRead,
        out: &mut dyn Write,
    ) -> io::Result<Went> {
        let found = match hands.look(job, out) {
            Ok(found) => found,
            Err(why) => {
                nothing(&why, change, whole, out)?;
                return Ok(Went::Refused);
            }
        };
        if found.begin == steps.count() {
            writeln!(out, "{}. There is nothing to write.", change.already)?;
            return Ok(Went::Already);
        }
        // What came to the reader since is not in this backup, so it must not be written over.
        if self.finished {
            writeln!(out, "{} from this backup is done. Take a new name for the next backup.", capital(change.a))?;
            return Ok(Went::Refused);
        }
        explain(&found, out)?;
        let Some(lead) = Lead::new(&found, &typed(input, out)?) else {
            self.stays(out)?;
            return Ok(Went::Refused);
        };
        // The next run knows by this note that it may go on from the backup, so without it nothing begins.
        let mut ready = |out: &mut dyn Write| {
            let of = self.earlier.as_ref().or(self.made.get()).map(|(description, _)| description);
            if let Some((originals, of)) = originals.zip(of) {
                if !originals::save(&self.place, of, originals, out)? {
                    return Ok(false);
                }
            }
            self.note_begin(change, out)
        };
        let noted = |step: &str| drop(note(&self.place, change.note, step));
        match hands.go(job, lead, &mut ready, &noted, out) {
            Ended::Done => {}
            Ended::Nothing(why) => {
                if let Some(why) = why {
                    nothing(&why, change, whole, out)?;
                    writeln!(out, "The reader changed while the question was open. Run it again.")?;
                }
                return Ok(Went::Refused);
            }
            Ended::Stopped(stopped) => {
                let _ = say(&stopped, out);
                return Ok(Went::Stopped(stopped));
            }
        }
        noted(change.done);
        Ok(Went::Done)
    }
}

fn begins(change: &Change) -> String {
    format!("{} begins", change.a)
}

/// Says why nothing is written.
fn nothing(why: &Why, change: &Change, whole: bool, out: &mut dyn Write) -> io::Result<()> {
    match why {
        Why::Changed => {}
        Why::Neither => {
            writeln!(
                out,
                "The reader is not as the backup has it, and not as {} that was cut off leaves it.",
                change.a
            )?;
            writeln!(out, "Something was written to it since, or {}.", change.since)?;
            if whole {
                writeln!(out, "inkswitch is whole on it. Begin again, with a new name for the backup.")?;
            }
        }
        why => writeln!(out, "{}: {why}.", change.cannot)?,
    }
    Ok(())
}
