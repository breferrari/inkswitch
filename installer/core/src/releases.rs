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
    /// What it is, in a few words for somebody who does not know it.
    pub about: Option<String>,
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

impl Firmware {
    /// Whether a file of this firmware may call itself so. A build of the night has the name of its release.
    #[must_use]
    pub fn may_call_itself(&self, name: &str) -> bool {
        let of_release = || self.name.strip_prefix(name).is_some_and(|rest| rest.starts_with(' '));
        self.name == name || (self.channel == Channel::Nightly && of_release())
    }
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
    /// The SHA-256 of the file as it is offered.
    pub sha256: [u8; 32],
    /// The SHA-256 of the app alone, as it lies in a slot, if the file has more in it.
    pub app_sha256: Option<[u8; 32]>,
    /// The document that has what was seen.
    pub proof: String,
    /// Where.
    pub on: Place,
    /// When, as year-month-day.
    pub date: String,
    /// Whether it slept, and woke into itself. `None` if nobody tried.
    pub slept_and_woke: Option<bool>,
}

/// Where something was seen. An emulator shows how code behaves, not how a reader does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Place {
    /// In the emulator only.
    Emulator,
    /// On a reader.
    Reader,
}

/// What is known of one file on one model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Known {
    /// This very file worked there.
    ThisFile(Place),
    /// Another file that says the same version worked there. A build of one's own may say it too.
    ThisVersion(Place),
    /// Nobody tried it.
    No,
}

/// A version that was not seen to work after the boot menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotSeen {
    /// Brand and name of the reader.
    pub model: String,
    /// The version.
    pub version: String,
    /// The SHA-256 of the app as it lies in a slot, if it is known.
    pub app_sha256: Option<[u8; 32]>,
    /// The project's name in its app description, for another file of that version. `None` if that says nothing.
    pub app_name: Option<String>,
    /// What an owner knows it as, where the app says something else.
    pub called: Option<String>,
    /// What was seen, and the way there is.
    pub way: String,
}

/// The entry of `not_seen_to_work` for the app with this SHA-256, or else for one that calls itself by this name and
/// version. Also whether it is that very app.
pub(crate) fn not_seen<'a>(
    all: &'a [Firmware],
    model: &str,
    sha256: &[u8; 32],
    own: Option<(&str, &str)>,
) -> Option<(&'a NotSeen, bool)> {
    let of_it = || all.iter().flat_map(|f| &f.not_seen_to_work).filter(|n| n.model == model);
    let same =
        |n: &&NotSeen| own.is_some_and(|(name, version)| n.app_name.as_deref() == Some(name) && n.version == version);
    let this = of_it().find(|n| n.app_sha256.as_ref() == Some(sha256)).map(|n| (n, true));
    this.or_else(|| of_it().find(same).map(|n| (n, false)))
}

/// The firmware of which this very app was seen on the model.
pub(crate) fn by_sum<'a>(all: &'a [Firmware], model: &str, sha256: &[u8; 32]) -> Option<&'a Firmware> {
    all.iter().find(|f| matches!(f.known(model, "", sha256), Known::ThisFile(_)))
}

impl Firmware {
    /// What is known of a file with this SHA-256, or of an app in a slot with it, that says it is `version`.
    #[must_use]
    pub fn known(&self, model: &str, version: &str, sha256: &[u8; 32]) -> Known {
        let of_it = || self.seen.iter().filter(|s| s.model == model);
        let this = |s: &&Seen| s.sha256 == *sha256 || s.app_sha256.as_ref() == Some(sha256);
        let file = of_it().filter(this).map(|s| s.on).max().map(Known::ThisFile);
        let same = || of_it().filter(|s| s.version == version).map(|s| s.on).max().map(Known::ThisVersion);
        file.or_else(same).unwrap_or(Known::No)
    }

    /// Whether nobody tried this version on the model. A build of the night without a version counts as such, and a release without one does not: then nobody
    /// knows which it is.
    #[must_use]
    pub fn is_untried(&self, model: &str, version: Option<&str>, sha256: Option<&[u8; 32]>) -> bool {
        match version {
            Some(version) => self.known(model, version, sha256.unwrap_or(&[0; 32])) == Known::No,
            None => self.channel == Channel::Nightly,
        }
    }

    /// The file with this SHA-256, if the project released it for another model than this one.
    ///
    /// The names changed over time, and a file may be there under two of them. So it counts as another model's only if its
    /// own release has a file for this model, and no file for this model has the same sum. Else it is not known.
    #[must_use]
    pub fn for_another<'a>(&self, model: &str, list: &'a [Offered], sha256: &[u8; 32]) -> Option<&'a Offered> {
        let pattern = self.pattern(model)?;
        let ours = |file: &&Offered| fits(pattern, &file.name);
        if list.iter().filter(ours).any(|file| file.sha256 == *sha256) {
            return None;
        }
        let known = |release: &str| list.iter().filter(ours).any(|file| file.release == release);
        list.iter().find(|file| file.sha256 == *sha256 && known(&file.release))
    }

    /// The file with this SHA-256, if the project released it for this model.
    #[must_use]
    pub fn released<'a>(&self, model: &str, list: &'a [Offered], sha256: &[u8; 32]) -> Option<&'a Offered> {
        let pattern = self.pattern(model)?;
        list.iter().find(|file| file.sha256 == *sha256 && fits(pattern, &file.name))
    }

    /// The files for this model, one for each version, with the highest version first. One from before a release, such as
    /// `2.1.0rc`, is never among them.
    #[must_use]
    pub fn by_version<'a>(&self, model: &str, list: &'a [Offered]) -> Vec<&'a Offered> {
        let ours = |file: &&Offered| self.pattern(model).is_some_and(|pattern| fits(pattern, &file.name));
        let mut all: Vec<_> =
            list.iter().filter(ours).filter_map(|file| Some((numbers(file.version())?, file))).collect();
        // The sort keeps the order of the list, so of two with the same version the first one counts.
        all.sort_by(|a, b| b.0.cmp(&a.0));
        all.dedup_by(|a, b| a.0 == b.0);
        all.into_iter().map(|(_, file)| file).collect()
    }

    /// The release that this is a build of the night of, by the name.
    #[must_use]
    pub fn release_in<'a>(&self, all: impl IntoIterator<Item = &'a Self>) -> Option<&'a Self> {
        all.into_iter().find(|of| of.name != self.name && self.may_call_itself(&of.name))
    }

    fn pattern(&self, model: &str) -> Option<&str> {
        self.files.iter().find_map(|(of, source)| match source {
            Source::Pattern(pattern) if of == model => Some(pattern.as_str()),
            _ => None,
        })
    }
}

/// `2.1.0` as numbers. `None` if there is anything else in it.
pub(crate) fn numbers(version: &str) -> Option<Vec<u32>> {
    let part = |text: &str| text.bytes().all(|b| b.is_ascii_digit()).then(|| text.parse().ok())?;
    version.split('.').map(part).collect()
}

/// A file in the project's list, with the SHA-256 that the list gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offered {
    /// The release that it belongs to.
    pub release: String,
    /// Its name.
    pub name: String,
    /// Its length in bytes.
    pub size: u64,
    /// Its checksum.
    pub sha256: [u8; 32],
}

impl Offered {
    /// The version, as the release is called.
    #[must_use]
    pub fn version(&self) -> &str {
        self.release.strip_prefix('v').unwrap_or(&self.release)
    }

    /// Where the file is. The release and the name came over the network, so there is no address if anything else than letters,
    /// digits and `. _ + -` is in them.
    #[must_use]
    pub fn address(&self, repository: &str) -> Option<String> {
        let plain = |text: &str| {
            !text.is_empty()
                && !text.starts_with('.')
                && text.bytes().all(|b| b.is_ascii_alphanumeric() || b"._+-".contains(&b))
        };
        let (release, name) = (&self.release, &self.name);
        (plain(release) && plain(name)).then(|| {
            let part = |text: &str| text.replace('+', "%2B");
            format!("https://github.com/{repository}/releases/download/{}/{}", part(release), part(name))
        })
    }
}

/// Whether a name fits a pattern, where `*` stands for anything.
fn fits(pattern: &str, name: &str) -> bool {
    let mut parts = pattern.split('*');
    let Some(mut rest) = parts.next().and_then(|first| name.strip_prefix(first)) else { return false };
    let Some(last) = parts.next_back() else { return rest.is_empty() };
    for part in parts {
        let Some(at) = rest.find(part) else { return false };
        rest = &rest[at + part.len()..];
    }
    rest.ends_with(last)
}

/// Reads the known firmwares. `models` are the readers by brand and name.
///
/// # Errors
/// Names the first firmware that does not fit: a name that the menu cannot show or that is there twice, an address that
/// is not https, a pattern without a list, a package without the sum of its app, a model that is not there, or a version that was seen and not seen to work.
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
        Ok(NotSeen {
            model: known(&plain(t, "model")?, models)?,
            version: plain(t, "version")?,
            app_sha256: t.contains_key("app_sha256").then(|| hash(&plain(t, "app_sha256")?)).transpose()?,
            app_name: t.contains_key("app_name").then(|| plain(t, "app_name")).transpose()?,
            called: t.contains_key("called").then(|| plain(t, "called")).transpose()?,
            way: plain(t, "way")?,
        })
    })?;
    let package = flag(table, "package")?;
    if package && seen.iter().any(|s| s.app_sha256.is_none()) {
        return Err(wrong("a package needs the app_sha256 of each version seen"));
    }
    if not_seen_to_work.iter().any(|n| seen.iter().any(|s| s.model == n.model && s.version == n.version)) {
        return Err(wrong("a version was seen to work and not seen to work"));
    }
    Ok(Firmware {
        name: name.to_owned(),
        about: one("about")?,
        project: address(&plain(table, "project")?)?,
        list,
        channel: match plain(table, "channel")?.as_str() {
            "release" => Channel::Release,
            "nightly" => Channel::Nightly,
            _ => return Err(wrong("channel is release or nightly")),
        },
        files,
        needs: one("needs")?,
        package,
        update: Some(plain(table, "update")?).filter(|u| u != "not known"),
        seen,
        not_seen_to_work,
    })
}

fn seen(table: &Toml, models: &[String]) -> Result<Seen, ProfileError> {
    let date = plain(table, "date")?;
    let parts: Vec<&str> = date.split('-').collect();
    let digits = |text: &str, length| text.len() == length && text.bytes().all(|b| b.is_ascii_digit());
    if !matches!(parts.as_slice(), [y, m, d] if digits(y, 4) && digits(m, 2) && digits(d, 2)) {
        return Err(wrong("date is year-month-day"));
    }
    Ok(Seen {
        model: known(&plain(table, "model")?, models)?,
        version: plain(table, "version")?,
        sha256: hash(&plain(table, "sha256")?)?,
        app_sha256: table.contains_key("app_sha256").then(|| hash(&plain(table, "app_sha256")?)).transpose()?,
        proof: plain(table, "proof")?,
        on: match plain(table, "on")?.as_str() {
            "reader" => Place::Reader,
            "emulator" => Place::Emulator,
            _ => return Err(wrong("on is reader or emulator")),
        },
        date,
        slept_and_woke: table.contains_key("slept_and_woke").then(|| flag(table, "slept_and_woke")).transpose()?,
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
