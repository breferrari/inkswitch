use std::fmt;

use toml::{Table as Toml, Value};

use crate::table::{Partition, READONLY};

/// The numbers by which a computer knows a USB device.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UsbId {
    /// The vendor.
    pub vendor: u16,
    /// The product.
    pub product: u16,
}

/// What is known about one model of reader. It is data from `profiles/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    /// The model's name.
    pub model: String,
    /// The name of its chip.
    pub chip: String,
    /// The chip revisions that were seen.
    pub revisions: Vec<String>,
    /// The size of its flash.
    pub flash_bytes: u32,
    /// How it shows on USB.
    pub usb: UsbId,
    /// How its owner gets it into download mode.
    pub download_mode: String,
    /// The SHA-256 that the shipped loader carries, if it is known.
    pub loader_sha256: Option<[u8; 32]>,
    /// Name, offset and size of each partition it is sold with.
    pub shipped: Vec<(String, u32, u32)>,
    /// The table that inkswitch writes.
    pub installed: Vec<Partition>,
    /// The types that partitions of that table had before, by name. A reader keeps them until it is installed anew.
    pub installed_before: Vec<(String, u8)>,
}

/// What is wrong with a profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileError(pub(crate) String);

impl fmt::Display for ProfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the profile is wrong: {}", self.0)
    }
}

impl std::error::Error for ProfileError {}

pub(crate) fn wrong(what: &str) -> ProfileError {
    ProfileError(what.to_owned())
}

pub(crate) fn string(table: &Toml, key: &str) -> Result<String, ProfileError> {
    table.get(key).and_then(Value::as_str).map(str::to_owned).ok_or_else(|| wrong(key))
}

fn number(table: &Toml, key: &str) -> Result<u32, ProfileError> {
    table.get(key).and_then(Value::as_integer).and_then(|n| n.try_into().ok()).ok_or_else(|| wrong(key))
}

fn section<'a>(table: &'a Toml, key: &str) -> Result<&'a Toml, ProfileError> {
    table.get(key).and_then(Value::as_table).ok_or_else(|| wrong(key))
}

impl Profile {
    /// Reads a profile and the partition table that inkswitch writes, which is a CSV file as ESP-IDF has them.
    ///
    /// # Errors
    /// Names the first value that is missing or cannot be read.
    pub fn parse(profile: &str, installed: &str) -> Result<Self, ProfileError> {
        let all: Toml = profile.parse().map_err(|e: toml::de::Error| wrong(e.message()))?;
        let chip = section(&all, "chip")?;
        let usb = string(chip, "usb_id")?;
        let usb = usb.split_once(':').and_then(|(v, p)| {
            Some(UsbId { vendor: u16::from_str_radix(v, 16).ok()?, product: u16::from_str_radix(p, 16).ok()? })
        });
        let revisions = chip.get("revisions").and_then(Value::as_array).ok_or_else(|| wrong("revisions"))?;
        let mut shipped = Vec::new();
        for (name, value) in section(&all, "table_as_shipped")? {
            let place = value.as_table().ok_or_else(|| wrong(name))?;
            shipped.push((name.clone(), number(place, "offset")?, number(place, "size")?));
        }
        shipped.sort_by_key(|p| p.1);
        let mut before = Vec::new();
        for (name, subtype) in section(&all, "types_installed_before")? {
            let subtype = subtype.as_integer().and_then(|n| n.try_into().ok()).ok_or_else(|| wrong(name))?;
            before.push((name.clone(), subtype));
        }
        let loader = string(section(&all, "loader_as_shipped")?, "sha256")?;
        Ok(Self {
            model: string(&all, "model")?,
            chip: string(chip, "name")?,
            revisions: revisions.iter().filter_map(Value::as_str).map(str::to_owned).collect(),
            flash_bytes: number(chip, "flash_bytes")?,
            usb: usb.ok_or_else(|| wrong("usb_id"))?,
            download_mode: string(&all, "download_mode")?,
            loader_sha256: if loader.is_empty() { None } else { Some(hash(&loader)?) },
            shipped,
            installed: csv(installed)?,
            installed_before: before,
        })
    }

    /// Whether inkswitch wrote this table: the one of this profile, or one with a type from before. Either may have both
    /// slots read-only, and never one alone.
    #[must_use]
    pub fn wrote(&self, table: &[Partition]) -> bool {
        let slot = |p: &Partition| p.kind == 0 && matches!(p.subtype, 0x10 | 0x11);
        let apart = table.iter().any(|p| p.flags & READONLY != 0);
        table.len() == self.installed.len()
            && table.iter().zip(&self.installed).all(|(p, ours)| {
                let before =
                    self.installed_before.iter().any(|(name, subtype)| (name, subtype) == (&p.label, &p.subtype));
                let subtype = if before { p.subtype } else { ours.subtype };
                let flags = if apart && slot(ours) { READONLY } else { 0 };
                *p == Partition { subtype, flags, ..ours.clone() }
            })
    }
}

pub(crate) fn hash(text: &str) -> Result<[u8; 32], ProfileError> {
    let mut out = [0; 32];
    if text.len() != 64 || !text.is_ascii() {
        return Err(wrong("sha256"));
    }
    for (i, byte) in out.iter_mut().enumerate() {
        let digits = text.get(2 * i..2 * i + 2).ok_or_else(|| wrong("sha256"))?;
        *byte = u8::from_str_radix(digits, 16).map_err(|_| wrong("sha256"))?;
    }
    Ok(out)
}

fn csv(text: &str) -> Result<Vec<Partition>, ProfileError> {
    let int = |s: &str| match s.strip_prefix("0x") {
        Some(hex) => u32::from_str_radix(hex, 16).ok(),
        None => s.parse().ok(),
    };
    let mut partitions = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let fields: Vec<&str> = line.split(',').map(str::trim).collect();
        let &[label, kind, subtype, offset, size] = fields.as_slice() else { return Err(wrong(line)) };
        let kind = match kind {
            "app" => Some(0),
            "data" => Some(1),
            other => int(other),
        };
        let subtype = match subtype {
            "factory" | "ota" => Some(0),
            "nvs" => Some(2),
            "coredump" => Some(3),
            "spiffs" => Some(0x82),
            "littlefs" => Some(0x83),
            other => match other.strip_prefix("ota_") {
                Some(n) => n.parse::<u32>().ok().filter(|n| *n < 16).map(|n| 0x10 + n),
                None => int(other),
            },
        };
        let byte = |n: Option<u32>| n.and_then(|n| u8::try_from(n).ok()).ok_or_else(|| wrong(line));
        partitions.push(Partition {
            kind: byte(kind)?,
            subtype: byte(subtype)?,
            offset: int(offset).ok_or_else(|| wrong(line))?,
            size: int(size).ok_or_else(|| wrong(line))?,
            label: label.to_owned(),
            flags: 0,
        });
    }
    Ok(partitions)
}
