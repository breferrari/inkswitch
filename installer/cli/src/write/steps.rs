//! Answers with esptool what the core's lead asks, and shows the owner where it is.

use std::io::{self, Write};
use std::path::Path;

use inkswitch_core::lead::{Answer, Ask, Found, Job, Lead, Led, Look, Looked, Place, State, Stopped, Why};

use super::{waiting, words};
use crate::esptool::{Esptool, Problem};

/// Who answers.
#[derive(Clone, Copy)]
pub(super) struct Hands<'a> {
    pub(super) esptool: &'a Esptool<'a>,
    /// The file of a whole backup. esptool gets it and no copy, because it holds saved networks and passwords.
    pub(super) file: Option<&'a Path>,
}

/// How a run of the lead ended.
pub(super) enum Ended {
    Done,
    /// Nothing was written. `None` if whoever made the last things ready told why.
    Nothing(Option<Why>),
    Stopped(Stopped),
}

impl Hands<'_> {
    /// What is there, and with which write to begin.
    pub(super) fn look(&self, job: &Job, out: &mut dyn Write) -> Result<Found, Why> {
        let (mut look, mut answer, mut said) = (Look::default(), Answer::Begin, false);
        loop {
            let ask = match look.next(job, answer) {
                Looked::Ask(ask) => ask,
                Looked::Found(found) => return Ok(found),
                Looked::No(why) => return Err(why),
            };
            answer = or_failed(self.compare_first(ask, &mut said, out));
        }
    }

    /// Goes through the writes. `ready` does what has to be there before the first one, and gives `false` if it told why
    /// that cannot be. `note` gets each step before it is done.
    ///
    /// From the first write on, a failure to print or to note does not end it: that would leave the list half done.
    pub(super) fn go(
        &self,
        job: &Job,
        mut lead: Lead,
        ready: &mut dyn FnMut(&mut dyn Write) -> io::Result<bool>,
        note: &dyn Fn(&str),
        out: &mut dyn Write,
    ) -> Ended {
        let (mut answer, mut said, mut told, mut last) = (Answer::Begin, false, false, None);
        loop {
            let ask = match lead.next(job, answer) {
                Led::Ask(ask) => ask,
                Led::Done => return Ended::Done,
                Led::Stopped(Stopped { state: State::Untouched, why, .. }) => {
                    return Ended::Nothing((!told).then_some(why))
                }
                Led::Stopped(stopped) => return Ended::Stopped(stopped),
            };
            answer = match (ask, lead.place(job)) {
                (Ask::Ready, _) => match ready(out) {
                    Ok(true) => Answer::Done,
                    Ok(false) => {
                        told = true;
                        Answer::Failed(String::new())
                    }
                    Err(e) => Answer::Failed(e.to_string()),
                },
                (_, None) => or_failed(self.compare_first(ask, &mut said, out)),
                (_, Some(place)) => {
                    let step = words::step(&place, matches!(ask, Ask::Write { .. }));
                    if last.as_ref() != Some(&step) {
                        let _ = writeln!(out, "{step}").and_then(|()| out.flush());
                        note(&step);
                        last = Some(step);
                    }
                    or_failed(self.answer(ask, out))
                }
            };
        }
    }

    /// Says once that it compares, which takes a while. Nothing is written yet, so a failure to print ends it.
    fn compare_first(&self, ask: Ask, said: &mut bool, out: &mut dyn Write) -> Result<Answer, Problem> {
        if !*said && ask != Ask::Address {
            writeln!(out, "Comparing the reader with the backup.")?;
            *said = true;
        }
        self.answer(ask, out)
    }

    fn answer(&self, ask: Ask, out: &mut dyn Write) -> Result<Answer, Problem> {
        let (esptool, mut waiting) = (self.esptool, waiting(out));
        Ok(match (ask, self.file) {
            (Ask::Address, _) => Answer::Address(esptool.mac()?),
            (Ask::Compare { offset, bytes }, None) => Answer::Holds(esptool.holds(offset, bytes, &mut waiting)?),
            (Ask::Compare { offset, .. }, Some(file)) => {
                Answer::Holds(esptool.holds_file(offset, file, &mut waiting)?)
            }
            (Ask::Read(range), _) => Answer::Bytes(esptool.flash(range)?),
            (Ask::Write { offset, bytes }, None) => {
                esptool.write(offset, bytes, &mut waiting)?;
                Answer::Done
            }
            (Ask::Write { offset, .. }, Some(file)) => {
                esptool.write_file(offset, file, &mut waiting)?;
                Answer::Done
            }
            // Whoever goes through the writes answers this one.
            (Ask::Ready, _) => Answer::Failed("nothing was made ready".to_owned()),
        })
    }
}

fn or_failed(answer: Result<Answer, Problem>) -> Answer {
    answer.unwrap_or_else(|problem| Answer::Failed(problem.to_string()))
}

/// Says where a list stopped, and why.
pub(super) fn say(stopped: &Stopped, out: &mut dyn Write) -> io::Result<()> {
    let step = stopped.at.as_ref().map(|at: &Place| words::step(at, true)).unwrap_or_default();
    writeln!(out, "\nStopped at {step}: {}", stopped.why)
}
