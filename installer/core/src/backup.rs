use std::fmt;

use md5::Md5;
use sha2::{Digest, Sha256};
use toml::{Table, Value};

use crate::check::inside;
use crate::chip::FlashRange;
use crate::profile::Profile;
use crate::report::Report;

const FORMAT: i64 = 1;
const FIRST_LINE: &str = "# Private, like the backup beside it: it has the address by which networks know this reader.";

/// The hashes of a whole flash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hashes {
    /// Its length in bytes.
    pub bytes: u64,
    /// In hexadecimal digits.
    pub sha256: String,
    /// The same. The chip can make this one itself, so a comparison with the chip vouches for it.
    pub md5: String,
}

impl Hashes {
    /// Of the bytes of a backup.
    #[must_use]
    pub fn of(flash: &[u8]) -> Self {
        let hex = |bytes: &[u8]| bytes.iter().map(|b| format!("{b:02x}")).collect();
        Self { bytes: flash.len() as u64, sha256: hex(&Sha256::digest(flash)), md5: hex(&Md5::digest(flash)) }
    }
}

/// What the file beside a backup says. It is written only after the backup was compared with the chip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Description {
    /// The model, or empty if no profile fitted.
    pub model: String,
    /// The chip's name, or empty if no profile has it.
    pub chip: String,
    /// The chip's revision.
    pub revision: String,
    /// The reader's MAC address. A restore tells by it whether a backup is from another reader.
    pub mac: String,
    /// When it was read, in UTC.
    pub date: String,
    /// The version of esptool that read it and compared it with the chip.
    pub esptool: String,
    /// Of the file.
    pub hashes: Hashes,
}

/// Why a file does not pass as a backup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackupFault {
    /// The description cannot be read. The first value that is wrong is named.
    Description(String),
    /// A later version of inkswitch wrote the description.
    Later,
    /// The file has another length than the description says.
    Length(u64, u64),
    /// The file has the length and not the content.
    Content,
}

impl fmt::Display for BackupFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Description(what) => write!(f, "its description cannot be read ({what})"),
            Self::Later => f.write_str("a later version of inkswitch wrote its description"),
            Self::Length(want, have) => write!(f, "it has {have} bytes, and its description says {want}"),
            Self::Content => f.write_str("it was changed after it was made"),
        }
    }
}

impl Description {
    /// The text of the file.
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut table = Table::new();
        table.insert("format".to_owned(), Value::Integer(FORMAT));
        for (key, value) in [
            ("model", &self.model),
            ("chip", &self.chip),
            ("revision", &self.revision),
            ("mac", &self.mac),
            ("date", &self.date),
            ("compared_with_chip_by_esptool", &self.esptool),
            ("sha256", &self.hashes.sha256),
            ("md5", &self.hashes.md5),
        ] {
            table.insert(key.to_owned(), Value::String(value.clone()));
        }
        table.insert("bytes".to_owned(), Value::Integer(i64::try_from(self.hashes.bytes).unwrap_or(i64::MAX)));
        format!("{FIRST_LINE}\n{table}")
    }

    /// Reads the text of the file.
    ///
    /// # Errors
    /// If it is not one that [`Self::to_text`] makes, or is from a later version.
    pub fn parse(text: &str) -> Result<Self, BackupFault> {
        let wrong = |what: &str| BackupFault::Description(what.to_owned());
        let table: Table = text.parse().map_err(|_| wrong("not a description"))?;
        match table.get("format").and_then(Value::as_integer) {
            Some(FORMAT) => {}
            Some(later) if later > FORMAT => return Err(BackupFault::Later),
            _ => return Err(wrong("format")),
        }
        let string = |key: &str| table.get(key).and_then(Value::as_str).map(str::to_owned).ok_or_else(|| wrong(key));
        let hash = |key: &str, digits: usize| {
            string(key).and_then(|h| {
                let sound = h.len() == digits && h.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
                if sound {
                    Ok(h)
                } else {
                    Err(wrong(key))
                }
            })
        };
        let bytes = table.get("bytes").and_then(Value::as_integer).and_then(|n| u64::try_from(n).ok());
        Ok(Self {
            model: string("model")?,
            chip: string("chip")?,
            revision: string("revision")?,
            mac: string("mac")?,
            date: string("date")?,
            esptool: string("compared_with_chip_by_esptool")?,
            hashes: Hashes {
                bytes: bytes.ok_or_else(|| wrong("bytes"))?,
                sha256: hash("sha256", 64)?,
                md5: hash("md5", 32)?,
            },
        })
    }

    /// Whether a file is the one that this describes. It does not tell who made either.
    ///
    /// # Errors
    /// Says what differs.
    pub fn compare(&self, file: &Hashes) -> Result<(), BackupFault> {
        if self.hashes.bytes != file.bytes {
            return Err(BackupFault::Length(self.hashes.bytes, file.bytes));
        }
        if self.hashes == *file {
            Ok(())
        } else {
            Err(BackupFault::Content)
        }
    }
}

/// What a flash held before a list of writes. Only what the list compares counts.
pub struct Before {
    flash: Vec<u8>,
}

impl Before {
    pub(crate) fn new(flash: Vec<u8>) -> Self {
        Self { flash }
    }

    /// The bytes at a range of the flash. Empty if it is shorter.
    #[must_use]
    pub fn bytes(&self, range: FlashRange) -> &[u8] {
        let begin = range.offset() as usize;
        self.flash.get(begin..begin + range.length() as usize).unwrap_or_default()
    }

    /// How long the flash is, in bytes.
    #[must_use]
    pub fn length(&self) -> usize {
        self.flash.len()
    }

    pub(crate) fn flash(&self) -> &[u8] {
        &self.flash
    }
}

/// A backup that is the one its description describes.
pub struct CheckedBackup {
    before: Before,
    pub(crate) chip: String,
    pub(crate) model: String,
}

impl CheckedBackup {
    /// What `check` finds inside it.
    #[must_use]
    pub fn holds(&self, profiles: &[Profile]) -> Report {
        inside(profiles, &self.chip, self.flash().to_vec())
    }

    /// Whether these are the bytes that passed the check.
    #[must_use]
    pub fn is(&self, bytes: &[u8]) -> bool {
        self.flash() == bytes
    }

    /// # Errors
    /// Says why the file does not pass.
    pub fn new(description: &Description, flash: Vec<u8>) -> Result<Self, BackupFault> {
        description.compare(&Hashes::of(&flash))?;
        Ok(Self { before: Before::new(flash), chip: description.chip.clone(), model: description.model.clone() })
    }

    /// The bytes at a range of the flash. Empty if the backup is shorter.
    #[must_use]
    pub fn bytes(&self, range: FlashRange) -> &[u8] {
        self.before.bytes(range)
    }

    /// It as what was there before a list of writes that was planned from it.
    #[must_use]
    pub fn before(&self) -> &Before {
        &self.before
    }

    pub(crate) fn flash(&self) -> &[u8] {
        self.before.flash()
    }

    pub(crate) fn part(&self, offset: u32, length: u32) -> Option<&[u8]> {
        self.flash().get(offset as usize..offset.checked_add(length)? as usize)
    }
}
