//! Two names that an owner can tell apart in the menu, before they gave any.
use crate::install::shown;

/// The longest name that the menu shows.
const LONGEST: usize = 32;

/// A firmware that a slot will hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Called<'a> {
    /// Its name in the menu if it stays, or what its file suggests.
    pub name: Option<&'a str>,
    /// Its version, as far as it says it.
    pub version: Option<&'a str>,
    /// Whether it is there already and stays.
    pub stays: bool,
}

/// A name for each slot. `None` where the firmware does not say one, or where there is none: then the owner has to give it.
///
/// Two that are called the same get what tells them apart behind the name. One that stays keeps its name, unless both do.
#[must_use]
pub fn called(two: [Option<Called>; 2]) -> [Option<String>; 2] {
    let plain = two.map(|one| one.and_then(|c| c.name).filter(|name| shown(name)).map(str::to_owned));
    let [Some(first), Some(second)] = &two else { return plain };
    if plain[0].is_none() || plain[0] != plain[1] {
        return plain;
    }
    let alone = first.stays != second.stays;
    let with = |ends: [Option<String>; 2]| {
        let mut names = plain.clone();
        for ((name, one), end) in names.iter_mut().zip([first, second]).zip(ends) {
            if !(alone && one.stays) {
                *name = name.as_deref().zip(end).and_then(|(name, end)| ending(name, &end));
            }
        }
        names
    };
    let versions = with([first, second].map(|one| one.version.map(str::to_owned)));
    if first.version != second.version && versions.iter().all(Option::is_some) && versions[0] != versions[1] {
        return versions;
    }
    with(["(first)", "(second)"].map(|end| Some(end.to_owned())))
}

/// The name with this behind it. Where that is too long the name is cut, and never the end. `None` if no name is left.
fn ending(name: &str, end: &str) -> Option<String> {
    let room = LONGEST.checked_sub(end.len() + 1).filter(|room| *room > 0)?;
    let whole = format!("{} {end}", name.get(..room.min(name.len()))?.trim_end());
    shown(&whole).then_some(whole)
}
