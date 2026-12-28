//! What the owner reads.

use std::io::{self, Write};

use inkswitch_core::image::Content;
use inkswitch_core::{Inkswitch, Layout, Loader, Missing, Note, Profile, Report};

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

pub(crate) fn restarted(result: &Result<(), Problem>, out: &mut dyn Write) -> io::Result<()> {
    match result {
        Ok(()) => {
            writeln!(out, "The reader was told to restart. If its screen stays as it is, press its reset button.")
        }
        Err(problem) => writeln!(out, "The reader could not be restarted ({problem}). Press its reset button."),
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
            let names: Vec<&str> = missing
                .iter()
                .map(|m| match m {
                    Missing::Loader => "the loader",
                    Missing::Table => "the partition table",
                    Missing::Menu => "the menu app",
                })
                .collect();
            writeln!(out, "inkswitch:  only partly installed. Not there: {}", names.join(", "))?;
        }
    }
    for note in &report.notes {
        write!(out, "Note: ")?;
        match note {
            Note::FusesWriteProtected(bits) => {
                writeln!(
                    out,
                    "some fuses of this reader are write-protected ({bits:#010x}). That locks nothing here."
                )?;
            }
            Note::ForcedDownloadOff => {
                writeln!(
                    out,
                    "a computer may not be able to start this reader's download mode. Its buttons may be needed."
                )?;
            }
            Note::UsbOtgOff => writeln!(out, "one of the chip's two USB devices is off. inkswitch does not use it.")?,
            Note::NewRevision(r) => writeln!(out, "no reader with chip revision {r} was seen before.")?,
            Note::RecordDamaged => writeln!(out, "inkswitch's record of the chosen firmware is damaged.")?,
            Note::RecordLater => writeln!(out, "a later version of inkswitch wrote the record of the choice.")?,
            Note::OtherChip(slot) => writeln!(out, "the firmware in {slot} is for another chip.")?,
        }
    }
    if report.refusals.is_empty() {
        return Ok(());
    }
    writeln!(out, "{because}")?;
    report.refusals.iter().try_for_each(|r| writeln!(out, "  - {r}"))
}
