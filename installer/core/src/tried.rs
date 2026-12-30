//! What is known of a firmware before it is written: whether it was tried with inkswitch, and what its own update does.
use sha2::{Digest, Sha256};

use crate::apart::details;
use crate::install::shown;
use crate::names;
use crate::releases::{numbers, Channel, Firmware, Known, Place};

/// What is known of one image on one model. It goes by what the image is and says, and never by what somebody took it for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tried {
    /// The known firmware that it is: by its SHA-256, or else by what it calls itself.
    pub firmware: Option<String>,
    /// The version that it says.
    pub version: Option<String>,
    /// How far it was tried.
    pub how: How,
    /// What its own update does to the other slot. `None` is "not known".
    pub update: Option<String>,
    /// A later version of the same firmware, the highest that was seen.
    pub older_than: Option<String>,
}

/// How far a firmware was tried under inkswitch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum How {
    /// This very file worked there.
    ThisFile(Place),
    /// Another file that says the same version worked there.
    ThisVersion(Place),
    /// Nobody tried this version, and it is newer than those that worked.
    Newer,
    /// Nobody tried this version.
    Never,
    /// It does not say what it is, or nobody here knows that firmware.
    CannotTell,
}

impl Tried {
    /// The same, next to what is on the reader: a later version of this firmware there counts like one that was seen.
    pub(crate) fn beside(mut self, there: &[Self]) -> Self {
        let Some(version) = self.version.as_deref().filter(|_| self.firmware.is_some()) else { return self };
        let same = there.iter().filter(|other| other.firmware == self.firmware);
        let later = same.filter_map(|other| other.version.as_deref()).filter(|other| is_older(version, other));
        self.older_than = highest(later.chain(self.older_than.as_deref())).map(str::to_owned);
        self
    }
}

/// `rules` is the text of `profiles/firmwares.txt`, `known` what `profiles/releases.toml` has, and `model` brand and name.
#[must_use]
pub fn tried(image: &[u8], rules: &str, known: &[Firmware], model: &str) -> Tried {
    let sum: [u8; 32] = Sha256::digest(image).into();
    let own = details(image);
    let name = names::suggest(own.as_ref().map(|d| d.name.as_str()), image, rules);
    let own = own.as_ref().map(|d| (d.name.as_str(), d.version.as_str()));
    let version = name.as_deref().and_then(|name| names::version(name, own, image, rules)).filter(|v| shown(v));
    let says = version.as_deref().unwrap_or_default();

    let is_this = |f: &&Firmware| matches!(f.known(model, "", &sum), Known::ThisFile(_));
    let calls = || known.iter().filter(|f| name.as_deref().is_some_and(|name| f.may_call_itself(name)));
    // A build of the night has the name of its release. Only a release has a version of numbers alone.
    let is_release = version.is_none() || numbers(says).is_some();
    let channel = if is_release { Channel::Release } else { Channel::Nightly };
    let firmware = known.iter().find(is_this);
    let firmware = firmware.or_else(|| calls().find(|f| matches!(f.known(model, says, &sum), Known::ThisVersion(_))));
    let firmware = firmware.or_else(|| calls().find(|f| f.channel == channel)).or_else(|| calls().next());
    let Some(firmware) = firmware else {
        return Tried { firmware: None, version, how: How::CannotTell, update: None, older_than: None };
    };

    let seen = firmware.seen.iter().filter(|s| s.model == model).map(|s| s.version.as_str());
    let highest = highest(seen);
    let how = match firmware.known(model, says, &sum) {
        Known::ThisFile(place) => How::ThisFile(place),
        Known::ThisVersion(place) => How::ThisVersion(place),
        Known::No if version.is_none() => How::CannotTell,
        Known::No if highest.is_some_and(|seen| is_older(seen, says)) => How::Newer,
        Known::No => How::Never,
    };
    let older_than = highest.filter(|seen| is_older(says, seen)).map(str::to_owned);
    Tried { firmware: Some(firmware.name.clone()), version, how, update: firmware.update.clone(), older_than }
}

/// Whether the first version is before the second. Versions that are not numbers alone cannot be told, and are not.
#[must_use]
pub fn is_older(one: &str, other: &str) -> bool {
    numbers(one).zip(numbers(other)).is_some_and(|(one, other)| one < other)
}

fn highest<'a>(versions: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    versions.filter_map(|v| Some((numbers(v)?, v))).max().map(|(_, v)| v)
}
