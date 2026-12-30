use crate::answers::{Answers, Stop, SECTOR};
use crate::apart::is_marked;
use crate::chip::{Chip, FlashRange, Operation, CHIPS};
use crate::image::{self, Content};
use crate::locks::locks;
use crate::profile::Profile;
use crate::record::{self, Sector};
use crate::report::{Inkswitch, Layout, Loader, Missing, Note, Refusal, Report, Slot};
use crate::revisions;
use crate::table::{self, Checksum, Partition, Table};

pub(crate) const TABLE_AT: u32 = 0x8000;
/// The loader and the table. What follows is nvs, where a firmware keeps the owner's networks: it is never read.
pub(crate) const START_BYTES: u32 = 0x9000;
/// Our loader is known by the text it logs at each start, in `bootloader_start.c`.
const LOADER_TEXT: &[u8] = b"inkswitch loader: ";
const MENU_NAME: &str = "inkswitch_menu";

/// What comes next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// This has to be asked, and [`check`] called again with the answer.
    Ask(Operation),
    /// Nothing is missing.
    Done(Box<Report>),
}

/// Decides from what a reader has answered so far. Start with no answers.
#[must_use]
pub fn check(profiles: &[Profile], answers: &Answers) -> Step {
    let mut report = Report::default();
    match look(profiles, answers, &mut report) {
        Err(Stop::Ask(operation)) => return Step::Ask(operation),
        Err(Stop::Unreadable) => report.refusals.push(Refusal::FlashUnreadable),
        Ok(()) => {}
    }
    Step::Done(Box::new(report))
}

/// Ends early where the rest cannot be told: what is in `report` then stands.
fn look(profiles: &[Profile], answers: &Answers, report: &mut Report) -> Result<(), Stop> {
    let security = answers.security.as_ref().ok_or(Stop::Ask(Operation::SecurityInfo))?;
    let flash_id = answers.flash_id.as_ref().ok_or(Stop::Ask(Operation::FlashId))?;
    if security.is_none() && flash_id.is_none() {
        report.refusals.push(Refusal::NoAnswer);
        return Ok(());
    }
    if flash_id.is_none() {
        report.refusals.push(Refusal::FlashIdUnreadable);
    }
    let Some(security) = security else {
        report.refusals.push(Refusal::SecurityUnreadable);
        return Ok(());
    };
    let known = CHIPS.iter().find(|c| u32::from(c.id) == security.chip_id);
    let mut fitting: Vec<&Profile> =
        known.map(|c| profiles.iter().filter(|p| p.chip == c.name).collect()).unwrap_or_default();
    let (Some(chip), false) = (known, fitting.is_empty()) else {
        report.refusals.push(Refusal::UnknownChip(security.chip_id));
        return Ok(());
    };
    report.chip = Some(chip.name.to_owned());
    locks(chip, security, answers, report)?;
    revisions::ask(chip, answers)?;

    let Some(flash_id) = flash_id else { return Ok(()) };
    fitting.retain(|p| flash_id.size() == Some(p.flash_bytes));
    let Some(flash_size) = flash_id.size().filter(|_| !fitting.is_empty()) else {
        report.refusals.push(Refusal::UnknownFlash(flash_id.manufacturer, flash_id.device));
        return Ok(());
    };

    contents(&fitting, chip, flash_size, answers, report)?;
    if let Some(profile) = fitting.iter().find(|p| Some(&p.model) == report.model.as_ref()) {
        if !profile.revisions.contains(&flash_id.revision) {
            report.notes.push(Note::NewRevision(flash_id.revision.clone()));
        }
    }
    Ok(())
}

/// What is in a whole flash that was read from a reader with this chip. Says nothing about the reader's locks.
#[must_use]
pub fn inside(profiles: &[Profile], chip: &str, flash: Vec<u8>) -> Report {
    let mut report = Report::default();
    let size = u32::try_from(flash.len()).unwrap_or(0);
    let fitting: Vec<&Profile> = profiles.iter().filter(|p| p.chip == chip && p.flash_bytes == size).collect();
    let known = CHIPS.iter().find(|c| c.name == chip);
    if let (Some(chip), Some(range), false) = (known, FlashRange::new(0, size, size), fitting.is_empty()) {
        let mut answers = Answers::default();
        answers.flash(range, Some(flash));
        report.chip = Some(chip.name.to_owned());
        if contents(&fitting, chip, size, &answers, &mut report).is_err() {
            report.refusals.push(Refusal::FlashUnreadable);
        }
    }
    report
}

fn contents(
    fitting: &[&Profile],
    chip: &Chip,
    flash_size: u32,
    answers: &Answers,
    report: &mut Report,
) -> Result<(), Stop> {
    let start = answers.bytes(0, START_BYTES, flash_size)?;
    let (loader, rest) = start.split_at_checked(TABLE_AT as usize).ok_or(Stop::Unreadable)?;
    let table = table::parse(rest.get(..table::TABLE_BYTES).ok_or(Stop::Unreadable)?, flash_size);
    let sound = table.fault.is_none() && table.checksum == Checksum::Right;
    let fits = fitting.iter().filter(|_| sound).find_map(|p| layout(p, &table).map(|l| (*p, l)));
    let kind = loader_kind(loader, chip, fits.map(|(profile, _)| profile));
    report.loader = Some(kind);
    if let Some(fault) = table.fault {
        report.refusals.push(Refusal::TableFault(fault));
        return Ok(());
    }
    if table.checksum != Checksum::Right {
        report.refusals.push(Refusal::TableChecksum);
        return Ok(());
    }
    let Some((profile, layout)) = fits else {
        let ours = kind == Loader::Ours;
        report.refusals.push(if ours { Refusal::OtherInkswitch } else { Refusal::UnknownTable });
        return Ok(());
    };
    report.model = Some(profile.model.clone());
    report.layout = Some(layout);
    report.apart = (layout == Layout::Installed).then(|| is_marked(&table.partitions));

    let content =
        |p: &Partition| image::read(p.size, |at, n| answers.bytes(p.offset + at, n, flash_size).map(<[u8]>::to_vec));
    for p in table.partitions.iter().filter(|p| p.kind == 0 && (0x10..0x20).contains(&p.subtype)) {
        let content = content(p)?;
        if matches!(&content, Content::Image(i) if i.chip != chip.id) {
            report.notes.push(Note::OtherChip(p.label.clone()));
        }
        report.slots.push(Slot { label: p.label.clone(), offset: p.offset, content });
    }

    let mut missing = Vec::new();
    if kind != Loader::Ours {
        missing.push(Missing::Loader);
    }
    if layout == Layout::Shipped {
        missing.push(Missing::Table);
    } else {
        let menu = table.find(0, 0).map(content).transpose()?;
        if !matches!(menu, Some(Content::Image(i)) if i.chip == chip.id && is_menu(&i)) {
            missing.push(Missing::Menu);
        }
        if let Some(p) = table.find(1, 0x40) {
            report.notes.extend(record_note(answers.bytes(p.offset, p.size, flash_size)?));
        }
    }
    report.inkswitch = Some(match (kind, layout) {
        (_, _) if missing.is_empty() => Inkswitch::Whole,
        (Loader::Ours, _) | (_, Layout::Installed) => Inkswitch::Partial(missing),
        _ => Inkswitch::Absent,
    });
    Ok(())
}

pub(crate) fn layout(profile: &Profile, table: &Table) -> Option<Layout> {
    if profile.wrote(&table.partitions) {
        return Some(Layout::Installed);
    }
    let same = table.partitions.len() == profile.shipped.len()
        && table.partitions.iter().zip(&profile.shipped).all(|(p, s)| (&p.label, p.offset, p.size) == (&s.0, s.1, s.2));
    same.then_some(Layout::Shipped)
}

pub(crate) fn is_our_loader(bytes: &[u8]) -> bool {
    bytes.windows(LOADER_TEXT.len()).any(|w| w == LOADER_TEXT)
}

pub(crate) fn is_menu(image: &image::Image) -> bool {
    image.details.as_ref().is_some_and(|d| d.name == MENU_NAME)
}

pub(crate) fn loader_kind(bytes: &[u8], chip: &Chip, profile: Option<&Profile>) -> Loader {
    let size = u32::try_from(bytes.len()).unwrap_or(0);
    let read = |at: u32, n: u32| bytes.get(at as usize..(at + n) as usize).map(<[u8]>::to_vec).ok_or(());
    let Ok(Content::Image(image)) = image::read(size, read) else { return Loader::Broken };
    if image.chip != chip.id {
        Loader::Broken
    } else if is_our_loader(bytes) {
        Loader::Ours
    } else if image.sha256.is_some() && profile.is_some_and(|p| p.loader_sha256 == image.sha256) {
        Loader::Shipped
    } else {
        Loader::Unknown
    }
}

fn record_note(partition: &[u8]) -> Option<Note> {
    let sectors: Vec<Sector> = partition.chunks(SECTOR as usize).map(record::decode).collect();
    if sectors.contains(&Sector::Later) {
        Some(Note::RecordLater)
    } else if sectors.iter().any(|s| matches!(s, Sector::Valid(_))) || partition.iter().all(|b| *b == 0xFF) {
        None
    } else {
        Some(Note::RecordDamaged)
    }
}
