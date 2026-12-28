use std::collections::BTreeMap;
use std::fmt;

use crate::chip::{Chip, FlashId, FlashRange, FuseRegister, Operation, SecurityInfo, CHIPS};
use crate::image::{self, Content};
use crate::profile::Profile;
use crate::record::{self, Sector};
use crate::table::{self, Checksum, Fault, Partition, Table};

const TABLE_AT: usize = 0x8000;
/// The loader and the table. What follows is nvs, where a firmware keeps the owner's networks: it is never read.
const START_BYTES: u32 = 0x9000;
const SECTOR: u32 = 4096;
/// Our loader is known by the text it logs at each start, in `bootloader_start.c`.
const LOADER_TEXT: &[u8] = b"inkswitch loader: ";
const MENU_NAME: &str = "inkswitch_menu";

/// What a reader has answered so far. A question that failed is kept as failed.
#[derive(Debug, Default, Clone)]
pub struct Answers {
    security: Option<Option<SecurityInfo>>,
    flash_id: Option<Option<FlashId>>,
    fuses: BTreeMap<FuseRegister, Option<u32>>,
    flash: BTreeMap<FlashRange, Option<Vec<u8>>>,
}

impl Answers {
    /// The answer to [`Operation::SecurityInfo`], or `None` if it failed.
    pub fn security(&mut self, answer: Option<SecurityInfo>) {
        self.security = Some(answer);
    }

    /// The answer to [`Operation::FlashId`], or `None` if it failed.
    pub fn flash_id(&mut self, answer: Option<FlashId>) {
        self.flash_id = Some(answer);
    }

    /// The answer to [`Operation::ReadFuse`], or `None` if it failed.
    pub fn fuse(&mut self, register: FuseRegister, answer: Option<u32>) {
        self.fuses.insert(register, answer);
    }

    /// The answer to [`Operation::ReadFlash`], or `None` if it failed. An answer of another length counts as failed.
    pub fn flash(&mut self, range: FlashRange, answer: Option<Vec<u8>>) {
        let whole = answer.filter(|bytes| u32::try_from(bytes.len()) == Ok(range.length()));
        self.flash.insert(range, whole);
    }

    /// The flash chip's id, if it was answered.
    #[must_use]
    pub fn known_flash_id(&self) -> Option<&FlashId> {
        self.flash_id.as_ref()?.as_ref()
    }

    /// All of the flash, if its size is known.
    #[must_use]
    pub fn whole_flash(&self) -> Option<FlashRange> {
        let size = self.known_flash_id()?.size()?;
        FlashRange::new(0, size, size)
    }

    /// Bytes from an answer that is there, or whole sectors to ask for.
    fn bytes(&self, offset: u32, length: u32, flash_size: u32) -> Result<&[u8], Stop> {
        let end = offset.checked_add(length).ok_or(Stop::Unreadable)?;
        for (range, answer) in &self.flash {
            if range.offset() <= offset && end <= range.offset() + range.length() {
                let from = (offset - range.offset()) as usize;
                let bytes = answer.as_ref().ok_or(Stop::Unreadable)?;
                return bytes.get(from..from + length as usize).ok_or(Stop::Unreadable);
            }
        }
        let first = offset - offset % SECTOR;
        let last = end.checked_next_multiple_of(SECTOR).ok_or(Stop::Unreadable)?;
        let range = FlashRange::new(first, last - first, flash_size).ok_or(Stop::Unreadable)?;
        Err(Stop::Ask(Operation::ReadFlash(range)))
    }
}

enum Stop {
    Ask(Operation),
    Unreadable,
}

/// What comes next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// This has to be asked, and [`check`] called again with the answer.
    Ask(Operation),
    /// Nothing is missing.
    Done(Box<Report>),
}

/// What was found, and every reason not to write to this reader.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Report {
    /// The model whose profile fits.
    pub model: Option<String>,
    /// The chip, if a profile has it.
    pub chip: Option<String>,
    /// Which of the profile's two tables the reader has.
    pub layout: Option<Layout>,
    /// Whose loader is at the beginning of the flash.
    pub loader: Option<Loader>,
    /// The slots for a firmware, in the order of the table.
    pub slots: Vec<Slot>,
    /// Whether inkswitch is there, once that can be told.
    pub inkswitch: Option<Inkswitch>,
    /// What the owner should know, and what is no reason to refuse.
    pub notes: Vec<Note>,
    /// With one of these, nothing may be written.
    pub refusals: Vec<Refusal>,
}

/// Which table the reader has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    /// The one the model is sold with.
    Shipped,
    /// The one inkswitch writes.
    Installed,
}

/// Whose loader it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Loader {
    /// inkswitch's.
    Ours,
    /// The one the model is sold with.
    Shipped,
    /// A loader of somebody else, or one whose hash the profile does not have.
    Unknown,
    /// No whole loader.
    Broken,
}

/// One slot for a firmware.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slot {
    /// Its name in the table.
    pub label: String,
    /// What is in it.
    pub content: Content,
}

/// Whether inkswitch is on the reader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inkswitch {
    /// Nothing of it.
    Absent,
    /// All of it.
    Whole,
    /// Some of it. An install that was cut off looks like this.
    Partial(Vec<Missing>),
}

/// A part of inkswitch that is not there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Missing {
    /// The loader.
    Loader,
    /// The table.
    Table,
    /// The menu app.
    Menu,
}

/// What is no reason to refuse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Note {
    /// Some fuses cannot be changed any more.
    FusesWriteProtected(u32),
    /// Download mode cannot be forced from the computer. Inferred from the fuse's description: only the buttons lead there.
    ForcedDownloadOff,
    /// The chip's other USB device is off. The installer does not use it.
    UsbOtgOff,
    /// The profile was not seen with this revision of the chip.
    NewRevision(String),
    /// Both sectors of the record hold something that is no record.
    RecordDamaged,
    /// A later version of inkswitch wrote the record.
    RecordLater,
    /// The slot's image is for another chip.
    OtherChip(String),
}

/// A lock that was set on the reader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lock {
    /// Only signed loaders start.
    SecureBoot,
    /// The flash is encrypted, or was.
    FlashEncryption,
    /// Download mode answers next to nothing.
    SecureDownload,
    /// There is no download mode.
    DownloadModeOff,
    /// The USB device is off.
    UsbOff,
    /// Download mode does not listen on USB.
    UsbDownloadOff,
    /// Another security setting, with the flags that are set.
    Other(u32),
}

/// A reason not to write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The port is there, and nothing answers in download mode.
    NoAnswer,
    /// The security information cannot be read.
    SecurityUnreadable,
    /// The flash chip does not say what it is.
    FlashIdUnreadable,
    /// A fuse word cannot be read.
    FuseUnreadable(FuseRegister),
    /// A part of the flash cannot be read.
    FlashUnreadable,
    /// No profile has this chip. Its number is given.
    UnknownChip(u32),
    /// No profile for this chip has a flash with this id.
    UnknownFlash(u8, u16),
    /// The table has a fault.
    TableFault(Fault),
    /// The table's MD5 is wrong, or it has none.
    TableChecksum,
    /// The table is neither the shipped nor the installed one of a profile.
    UnknownTable,
    /// A lock is set.
    Locked(Lock),
}

impl fmt::Display for Lock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SecureBoot => f.write_str("secure boot is on"),
            Self::FlashEncryption => f.write_str("flash encryption is on, or was"),
            Self::SecureDownload => f.write_str("secure download mode is on"),
            Self::DownloadModeOff => f.write_str("download mode is off"),
            Self::UsbOff => f.write_str("USB is off"),
            Self::UsbDownloadOff => f.write_str("download mode over USB is off"),
            Self::Other(flags) => write!(f, "another security setting is on (flags {flags:#010x})"),
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoAnswer => f.write_str("the reader does not answer in download mode"),
            Self::SecurityUnreadable => {
                f.write_str("the security information cannot be read, so a lock cannot be ruled out")
            }
            Self::FlashIdUnreadable => f.write_str("the flash chip's id cannot be read"),
            Self::FuseUnreadable(r) => {
                write!(f, "the fuse word at {:#010x} cannot be read, so a lock cannot be ruled out", r.address())
            }
            Self::FlashUnreadable => f.write_str("a part of the flash cannot be read"),
            Self::UnknownChip(id) => write!(f, "no profile has this chip (number {id})"),
            Self::UnknownFlash(maker, device) => {
                write!(f, "no profile has a flash of this size (id {maker:02x} {device:04x})")
            }
            Self::TableFault(fault) => f.write_str(match fault {
                Fault::Empty => "there is no partition table",
                Fault::Damaged => "the partition table is damaged",
                Fault::Outside => "the partition table has a partition outside the flash",
                Fault::Overlap => "the partition table has partitions that overlap",
            }),
            Self::TableChecksum => f.write_str("the partition table's check value is wrong or missing"),
            Self::UnknownTable => f.write_str("no profile has this partition table"),
            Self::Locked(lock) => write!(f, "the reader is locked: {lock}"),
        }
    }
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
    let (loader, rest) = start.split_at_checked(TABLE_AT).ok_or(Stop::Unreadable)?;
    let table = table::parse(rest.get(..table::TABLE_BYTES).ok_or(Stop::Unreadable)?, flash_size);
    let mut kind = loader_kind(loader, chip, None);
    report.loader = Some(kind);
    if let Some(fault) = table.fault {
        report.refusals.push(Refusal::TableFault(fault));
        return Ok(());
    }
    if table.checksum != Checksum::Right {
        report.refusals.push(Refusal::TableChecksum);
        return Ok(());
    }
    let fits = fitting.iter().find_map(|p| layout(p, &table).map(|l| (*p, l)));
    let Some((profile, layout)) = fits else {
        report.refusals.push(Refusal::UnknownTable);
        return Ok(());
    };
    kind = loader_kind(loader, chip, Some(profile));
    report.model = Some(profile.model.clone());
    report.layout = Some(layout);
    report.loader = Some(kind);

    let content =
        |p: &Partition| image::read(p.size, |at, n| answers.bytes(p.offset + at, n, flash_size).map(<[u8]>::to_vec));
    for p in table.partitions.iter().filter(|p| p.kind == 0 && (0x10..0x20).contains(&p.subtype)) {
        let content = content(p)?;
        if matches!(&content, Content::Image(i) if i.chip != chip.id) {
            report.notes.push(Note::OtherChip(p.label.clone()));
        }
        report.slots.push(Slot { label: p.label.clone(), content });
    }

    let mut missing = Vec::new();
    if kind != Loader::Ours {
        missing.push(Missing::Loader);
    }
    if layout == Layout::Shipped {
        missing.push(Missing::Table);
    } else {
        let menu = table.find(0, 0).map(content).transpose()?;
        let is_ours = |i: &image::Image| i.chip == chip.id && i.details.as_ref().is_some_and(|d| d.name == MENU_NAME);
        if !matches!(menu, Some(Content::Image(i)) if is_ours(&i)) {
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

fn layout(profile: &Profile, table: &Table) -> Option<Layout> {
    if table.partitions == profile.installed {
        return Some(Layout::Installed);
    }
    let same = table.partitions.len() == profile.shipped.len()
        && table.partitions.iter().zip(&profile.shipped).all(|(p, s)| (&p.label, p.offset, p.size) == (&s.0, s.1, s.2));
    same.then_some(Layout::Shipped)
}

fn loader_kind(bytes: &[u8], chip: &Chip, profile: Option<&Profile>) -> Loader {
    let size = u32::try_from(bytes.len()).unwrap_or(0);
    let read = |at: u32, n: u32| bytes.get(at as usize..(at + n) as usize).map(<[u8]>::to_vec).ok_or(());
    let Ok(Content::Image(image)) = image::read(size, read) else { return Loader::Broken };
    if image.chip != chip.id {
        Loader::Broken
    } else if bytes.windows(LOADER_TEXT.len()).any(|w| w == LOADER_TEXT) {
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

fn locks(chip: &Chip, security: &SecurityInfo, answers: &Answers, report: &mut Report) -> Result<(), Stop> {
    let mut words = [0; 4];
    for (word, register) in words.iter_mut().zip(chip.data) {
        match answers.fuses.get(&register).ok_or(Stop::Ask(Operation::ReadFuse(register)))? {
            Some(value) => *word = *value,
            None => report.refusals.push(Refusal::FuseUnreadable(register)),
        }
    }
    match answers.fuses.get(&chip.write_protect).ok_or(Stop::Ask(Operation::ReadFuse(chip.write_protect)))? {
        Some(0) => {}
        Some(value) => report.notes.push(Note::FusesWriteProtected(*value)),
        None => report.refusals.push(Refusal::FuseUnreadable(chip.write_protect)),
    }
    let [data0, data1, data2, data3] = words;
    let bit = |word: u32, n: u32| word & (1 << n) != 0;
    if bit(data0, 12) {
        report.notes.push(Note::ForcedDownloadOff);
    }
    if bit(data0, 13) {
        report.notes.push(Note::UsbOtgOff);
    }
    // Bits 0 and 2 of the flags are secure boot and secure download. The rest has no name here and is still a lock.
    let other = security.flags & !0b101;
    let found = [
        (Lock::SecureBoot, bit(security.flags, 0) || bit(data2, 20)),
        (Lock::FlashEncryption, security.crypt_count != 0 || data1 & (0b111 << 18) != 0),
        (Lock::SecureDownload, bit(security.flags, 2) || bit(data3, 5)),
        (Lock::DownloadModeOff, bit(data3, 0)),
        (Lock::UsbOff, bit(data2, 23)),
        (Lock::UsbDownloadOff, bit(data3, 4) || bit(data3, 31)),
        (Lock::Other(other), other != 0),
    ];
    report.refusals.extend(found.into_iter().filter(|(_, set)| *set).map(|(lock, _)| Refusal::Locked(lock)));
    Ok(())
}
