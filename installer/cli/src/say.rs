//! What the owner reads.

use std::io::{self, Write};

use inkswitch_core::image::Content;
use inkswitch_core::{Inkswitch, Layout, Loader, Profile, Report};

use crate::esptool::Problem;
use crate::ports::NoPort;

pub(crate) fn download_mode<'a>(profiles: impl Iterator<Item = &'a Profile>, out: &mut dyn Write) -> io::Result<()> {
    writeln!(out, "To get into download mode by hand:")?;
    for p in profiles {
        writeln!(out, "  {}: {}", p.model, p.download_mode)?;
    }
    Ok(())
}

pub(crate) fn no_port(reason: &NoPort, profiles: &[Profile], out: &mut dyn Write) -> io::Result<()> {
    match reason {
        NoPort::None => {
            writeln!(out, "No reader was found. Connect it with a cable that carries data, and wake it.")?;
            download_mode(profiles.iter(), out)?;
            writeln!(out, "Some readers were locked before they were sold, and never show themselves over USB.")?;
            writeln!(out, "Such a reader looks exactly like this one, and inkswitch cannot be put on it.")
        }
        NoPort::Many(names) => {
            writeln!(out, "More than one reader is connected. Name one with --port:")?;
            names.iter().try_for_each(|n| writeln!(out, "  {n}"))
        }
        NoPort::NotAReader(name) => writeln!(out, "The system lists no reader on {name}."),
    }
}

/// By what was seen on one reader: with esptool's stub still on the chip, Power does nothing while the cable is in, and starts
/// the reader once it is off. The reset button is what ends download mode that was entered with the buttons.
pub(crate) const BY_HAND: &str =
    "take the cable off and press Power. If that does not help, press its reset button and then Power.";

pub(crate) fn restarted(result: &Result<(), Problem>, out: &mut dyn Write) -> io::Result<()> {
    match result {
        Ok(()) => {
            writeln!(out, "The reader was told to restart. If its screen stays as it is, {BY_HAND}")
        }
        Err(problem) => writeln!(out, "The reader could not be restarted ({problem}). To start it, {BY_HAND}"),
    }
}

/// `because` leads to the reasons to refuse, if there are any.
pub(crate) fn report(report: &Report, because: &str, out: &mut dyn Write) -> io::Result<()> {
    if let Some(model) = &report.model {
        writeln!(out, "Reader:     {model}")?;
    }
    if let Some(layout) = report.layout {
        let text = match layout {
            Layout::Shipped => "as it is sold",
            Layout::Installed => "inkswitch's",
        };
        writeln!(out, "Partitions: {text}")?;
    }
    if let Some(loader) = report.loader {
        let text = match loader {
            Loader::Ours => "inkswitch's",
            Loader::Shipped => "as it is sold",
            Loader::Unknown => "not known",
            Loader::Broken => "none that is whole",
        };
        writeln!(out, "Loader:     {text}")?;
    }
    for slot in &report.slots {
        write!(out, "{:<12}", format!("{}:", slot.label))?;
        match &slot.content {
            Content::None => writeln!(out, "empty")?,
            Content::Broken => writeln!(out, "a firmware that is not whole")?,
            Content::Image(image) => {
                match &image.details {
                    Some(d) => write!(out, "calls itself {} {}", d.name, d.version)?,
                    None => write!(out, "a firmware without a name")?,
                }
                // Many firmwares carry the name of a library, so the beginning of the hash tells two of them apart.
                if let Some([a, b, c, d, ..]) = image.sha256 {
                    write!(out, ", {a:02x}{b:02x}{c:02x}{d:02x}")?;
                }
                writeln!(out, ", {} bytes", image.length)?;
            }
        }
    }
    match &report.inkswitch {
        None => {}
        Some(Inkswitch::Absent) => writeln!(out, "inkswitch:  not installed")?,
        Some(Inkswitch::Whole) => writeln!(out, "inkswitch:  installed")?,
        Some(Inkswitch::Partial(missing)) => {
            let names: Vec<String> = missing.iter().map(ToString::to_string).collect();
            writeln!(out, "inkswitch:  only partly installed. Not there: {}", names.join(", "))?;
        }
    }
    for note in &report.notes {
        writeln!(out, "Note: {note}")?;
    }
    if report.refusals.is_empty() {
        return Ok(());
    }
    writeln!(out, "{because}")?;
    report.refusals.iter().try_for_each(|r| writeln!(out, "  - {r}"))
}
