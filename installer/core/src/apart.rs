//! Slots that a firmware is told not to write, so that its own update does not go over the other firmware.
//!
//! The mark is a flag in the partition table. A firmware reads the table itself, and ESP-IDF refuses the write there.
use crate::check::TABLE_AT;
use crate::image::{self, Content, Details};
use crate::names;
use crate::profile::Profile;
use crate::steps::{Part, Write};
use crate::table::{self, Partition, READONLY};

/// Whether a firmware leaves a slot with the mark alone, by the version of ESP-IDF that its image names. It is no proof: a
/// firmware can go past ESP-IDF.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keeps {
    /// ESP-IDF 5.2 or later, which knows the mark.
    Yes,
    /// An earlier one, which does not.
    No,
    /// The image does not say, or not in a way that can be read.
    Unknown,
}

impl Keeps {
    /// What the image says.
    #[must_use]
    pub fn of(image: &[u8]) -> Self {
        details(image).map_or(Self::Unknown, |details| Self::by(&details.idf))
    }

    /// `idf` is a version as ESP-IDF writes it, such as `v5.5.5` or `v6.1-dirty`.
    fn by(idf: &str) -> Self {
        // The mark came while 5.2 was made, so a build from then may not know it.
        if idf.strip_prefix('v').unwrap_or(idf).starts_with("5.2-dev") {
            return Self::Unknown;
        }
        let mut numbers = idf.strip_prefix('v').unwrap_or(idf).splitn(3, ['.', '-']).map(str::parse::<u16>);
        match (numbers.next(), numbers.next()) {
            (Some(Ok(major)), Some(Ok(minor))) if (major, minor) >= (5, 2) => Self::Yes,
            (Some(Ok(_)), Some(Ok(_))) => Self::No,
            _ => Self::Unknown,
        }
    }
}

/// What the images in both slots say that they are. After its own update a firmware is in both, and it goes on like that: no
/// other one is there to lose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pair {
    /// One firmware, with this name, in whatever versions.
    One(String),
    /// Two firmwares.
    Two,
    /// At least one image does not say it. They are taken for two.
    Unsaid,
}

impl Pair {
    /// `rules` is the text of `profiles/firmwares.txt`.
    pub(crate) fn of(images: [&[u8]; 2], rules: &str) -> Self {
        match images.map(|image| names::suggest(details(image).as_ref().map(|d| d.name.as_str()), image, rules)) {
            [Some(first), Some(second)] if first == second => Self::One(first),
            [Some(_), Some(_)] => Self::Two,
            _ => Self::Unsaid,
        }
    }

    pub(crate) fn is_one(&self) -> bool {
        matches!(self, Self::One(_))
    }
}

pub(crate) fn details(image: &[u8]) -> Option<Details> {
    let part = |at: u32, n: u32| image.get(at as usize..at as usize + n as usize).map(<[u8]>::to_vec).ok_or(());
    match image::read(u32::try_from(image.len()).ok()?, part) {
        Ok(Content::Image(image)) => image.details,
        _ => None,
    }
}

/// Whether this table has the mark on both slots.
#[must_use]
pub fn is_marked(table: &[Partition]) -> bool {
    let mut slots = table.iter().filter(|p| is_slot(p)).peekable();
    slots.peek().is_some() && slots.all(|p| p.flags & READONLY != 0)
}

/// The table with the mark on both slots, and nothing else changed.
pub(crate) fn marked(table: &[Partition]) -> Vec<Partition> {
    let flags = |p: &Partition| if is_slot(p) { p.flags | READONLY } else { p.flags };
    table.iter().map(|p| Partition { flags: flags(p), ..p.clone() }).collect()
}

/// The write that brings the mark to a reader with this flash. The inner `None` is for one that has it already, so that the
/// table is not written without need. `None` if the table is none that inkswitch wrote.
pub(crate) fn write(profile: &Profile, flash: &[u8]) -> Option<Option<Write>> {
    let at = TABLE_AT as usize;
    let now = table::parse(flash.get(at..at + table::TABLE_BYTES)?, profile.flash_bytes).partitions;
    if !profile.wrote(&now) {
        return None;
    }
    if is_marked(&now) {
        return Some(None);
    }
    Some(Some(Write::new(Part::Table, TABLE_AT, table::build(&marked(&now))?)))
}

fn is_slot(partition: &Partition) -> bool {
    partition.kind == 0 && matches!(partition.subtype, 0x10 | 0x11)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_of_esp_idf() {
        for idf in ["v5.5.5", "v6.1-dirty", "v5.2", "5.2.1", "v5.2-beta1", "v10.0", "v5.4.1-426-g3ad36321ea"] {
            assert_eq!(Keeps::by(idf), Keeps::Yes, "{idf}");
        }
        for idf in ["v5.1.6", "v4.4.7-dirty", "5.1", "v3.3"] {
            assert_eq!(Keeps::by(idf), Keeps::No, "{idf}");
        }
        for idf in ["", "v5", "master", "3ad36321ea", "-128-NOTFOUND", "v5.x", "v5.2-dev-3903-g66992aca7a"] {
            assert_eq!(Keeps::by(idf), Keeps::Unknown, "{idf}");
        }
    }
}
