//! The firmwares that are known by name, as `profiles/releases.toml` has them.

use toml::{Table as Toml, Value};

use crate::install;
use crate::models::plain;
use crate::profile::{hash, wrong, ProfileError};

/// A firmware that an owner can choose by name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Firmware {
    /// What the boot menu will call it.
    pub name: String,
    /// The address of its project.
    pub project: String,
    /// The GitHub repository whose releases a page may read.
    pub list: Option<String>,
    /// Whether it is a release or a build of the night.
    pub channel: Channel,
    /// For each model, how to find its file.
    pub files: Vec<(String, Source)>,
    /// What it wants beyond a slot.
    pub needs: Option<String>,
    /// Whether the file is a whole flash, from which only the app is taken.
    pub package: bool,
    /// What its own update does to the other slot. `None` is "not known".
    pub update: Option<String>,
    /// The versions that were seen to work under inkswitch.
    pub seen: Vec<Seen>,
    /// The versions that were tried and not seen to work.
    pub not_seen_to_work: Vec<NotSeen>,
}

/// How often a firmware comes out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    /// The project released it.
    Release,
    /// A build of the project's development.
    Nightly,
}

/// How to find the file for a model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// The name in the project's list, where `*` stands for anything.
    Pattern(String),
    /// A page to go to.
    Link(String),
}

/// A version that worked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seen {
    /// Brand and name of the reader.
    pub model: String,
    /// The version, as the firmware or its project writes it.
    pub version: String,
    /// The SHA-256 of the file, if it was written down.
    pub sha256: Option<[u8; 32]>,
    /// Where.
    pub on: Place,
    /// When, as year-month-day.
    pub date: String,
    /// Whether it slept, and woke into itself.
    pub slept_and_woke: bool,
}

/// Where something was seen. An emulator shows how code behaves, not how a reader does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Place {
    /// In the emulator only.
    Emulator,
    /// On a reader.
    Reader,
}

/// A version that was not seen to work after the boot menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotSeen {
    /// Brand and name of the reader.
    pub model: String,
    /// The version.
    pub version: String,
    /// What was seen, and the way there is.
    pub way: String,
}

impl Firmware {
    /// The best place where this version was seen to work on this model, or `None` if it never was.
    #[must_use]
    pub fn seen_on(&self, model: &str, version: &str) -> Option<Place> {
        self.seen.iter().filter(|s| s.model == model && s.version == version).map(|s| s.on).max()
    }
}

/// Reads the known firmwares. `models` are the readers by brand and name.
///
/// # Errors
/// Names the first firmware that does not fit: a name that the menu cannot show or that is there twice, an address that
/// is not https, a pattern without a list, a model that is not there, or a version that was seen and not seen to work.
pub fn releases(text: &str, models: &[String]) -> Result<Vec<Firmware>, ProfileError> {
    let all: Toml = text.parse().map_err(|e: toml::de::Error| wrong(e.message()))?;
    let mut firmwares: Vec<Firmware> = Vec::new();
    for value in all.get("firmware").and_then(Value::as_array).ok_or_else(|| wrong("firmware"))? {
        let table = value.as_table().ok_or_else(|| wrong("firmware"))?;
        let name = plain(table, "name")?;
        let firmware = read(&name, table, models).map_err(|e| wrong(&format!("{name}: {}", e.0)))?;
        if firmwares.iter().any(|f| f.name == name) {
            return Err(wrong(&format!("{name} is there twice")));
        }
        firmwares.push(firmware);
    }
    Ok(firmwares)
}

fn read(name: &str, table: &Toml, models: &[String]) -> Result<Firmware, ProfileError> {
    if !install::shown(name) {
        return Err(wrong("the menu cannot show this name"));
    }
    let one = |key: &str| table.contains_key(key).then(|| plain(table, key)).transpose();
    let list = one("list")?;
    if list.as_ref().is_some_and(|l| l.split('/').count() != 2 || l.split('/').any(str::is_empty)) {
        return Err(wrong("list is not a repository"));
    }
    let mut files = Vec::new();
    for (model, file) in table.get("files").and_then(Value::as_table).ok_or_else(|| wrong("files"))? {
        let file = file.as_str().ok_or_else(|| wrong("files"))?;
        let source = if file.contains("://") { Source::Link(address(file)?) } else { Source::Pattern(file.to_owned()) };
        if matches!(source, Source::Pattern(_)) && (list.is_none() || file.is_empty()) {
            return Err(wrong("a pattern needs a list"));
        }
        files.push((known(model, models)?, source));
    }
    let seen = each(table, "seen", |t| seen(t, models))?;
    let not_seen_to_work = each(table, "not_seen_to_work", |t| {
        Ok(NotSeen { model: known(&plain(t, "model")?, models)?, version: plain(t, "version")?, way: plain(t, "way")? })
    })?;
    if not_seen_to_work.iter().any(|n| seen.iter().any(|s| s.model == n.model && s.version == n.version)) {
        return Err(wrong("a version was seen to work and not seen to work"));
    }
    Ok(Firmware {
        name: name.to_owned(),
        project: address(&plain(table, "project")?)?,
        list,
        channel: match plain(table, "channel")?.as_str() {
            "release" => Channel::Release,
            "nightly" => Channel::Nightly,
            _ => return Err(wrong("channel is release or nightly")),
        },
        files,
        needs: one("needs")?,
        package: flag(table, "package")?,
        update: Some(plain(table, "update")?).filter(|u| u != "not known"),
        seen,
        not_seen_to_work,
    })
}

fn seen(table: &Toml, models: &[String]) -> Result<Seen, ProfileError> {
    let sha256 = table.get("sha256").and_then(Value::as_str).ok_or_else(|| wrong("sha256"))?;
    let date = plain(table, "date")?;
    let parts: Vec<&str> = date.split('-').collect();
    let digits = |text: &str, length| text.len() == length && text.bytes().all(|b| b.is_ascii_digit());
    if !matches!(parts.as_slice(), [y, m, d] if digits(y, 4) && digits(m, 2) && digits(d, 2)) {
        return Err(wrong("date is year-month-day"));
    }
    Ok(Seen {
        model: known(&plain(table, "model")?, models)?,
        version: plain(table, "version")?,
        sha256: if sha256.is_empty() { None } else { Some(hash(sha256)?) },
        on: match plain(table, "on")?.as_str() {
            "reader" => Place::Reader,
            "emulator" => Place::Emulator,
            _ => return Err(wrong("on is reader or emulator")),
        },
        date,
        slept_and_woke: table.get("slept_and_woke").and_then(Value::as_bool).ok_or_else(|| wrong("slept_and_woke"))?,
    })
}

fn each<T>(table: &Toml, key: &str, read: impl Fn(&Toml) -> Result<T, ProfileError>) -> Result<Vec<T>, ProfileError> {
    let Some(all) = table.get(key) else { return Ok(Vec::new()) };
    let all = all.as_array().ok_or_else(|| wrong(key))?;
    all.iter().map(|one| read(one.as_table().ok_or_else(|| wrong(key))?)).collect()
}

fn flag(table: &Toml, key: &str) -> Result<bool, ProfileError> {
    table.get(key).map_or(Ok(false), |value| value.as_bool().ok_or_else(|| wrong(key)))
}

fn known(model: &str, models: &[String]) -> Result<String, ProfileError> {
    models.iter().find(|m| *m == model).cloned().ok_or_else(|| wrong(&format!("{model} is no model")))
}

fn address(text: &str) -> Result<String, ProfileError> {
    let host = text.strip_prefix("https://").map(|rest| rest.split('/').next().unwrap_or_default());
    if host.is_some_and(|h| h.contains('.')) && !text.contains(char::is_whitespace) {
        Ok(text.to_owned())
    } else {
        Err(wrong(&format!("{text} is no https address")))
    }
}
