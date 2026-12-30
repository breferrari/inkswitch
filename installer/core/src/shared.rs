//! What two firmwares do to each other's settings, as `profiles/releases.toml` has it.
use toml::{Table as Toml, Value};

use crate::models::plain;
use crate::profile::{wrong, ProfileError};

/// What was found out about two firmwares, each in one version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shared {
    /// Name and version of each. Their order says nothing.
    pub two: [(String, String); 2],
    /// What they share in the reader's flash.
    pub flash: Finding,
    /// What they share on the card.
    pub card: Finding,
    /// The document that has it.
    pub proof: String,
}

/// One finding, and how it was made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// What it is, for the owner.
    pub text: String,
    /// How it was found.
    pub from: From,
}

/// How something was found out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum From {
    /// On a reader.
    Reader,
    /// In the emulator only.
    Emulator,
    /// Read in the source, and not tried.
    Source,
}

/// Reads all of them. `firmwares` are the names that are known.
///
/// # Errors
/// Names the first that does not fit: a firmware that is not known, a pair of one, and a pair that is there twice.
pub fn shared(text: &str, firmwares: &[&str]) -> Result<Vec<Shared>, ProfileError> {
    let all: Toml = text.parse().map_err(|e: toml::de::Error| wrong(e.message()))?;
    let mut found: Vec<Shared> = Vec::new();
    for one in all.get("shared").map_or(Some(&Vec::new()), Value::as_array).ok_or_else(|| wrong("shared"))? {
        let one = one.as_table().ok_or_else(|| wrong("shared"))?;
        let two = [firmware(one, "one")?, firmware(one, "other")?];
        if let Some((name, _)) = two.iter().find(|(name, _)| !firmwares.contains(&name.as_str())) {
            return Err(wrong(&format!("shared: {name} is no known firmware")));
        }
        let [(first, a), (second, b)] = &two;
        if first == second {
            return Err(wrong(&format!("shared: {first} is there with itself")));
        }
        if of(&found, [(first, a), (second, b)]).is_some() {
            return Err(wrong(&format!("shared: {first} and {second} are there twice")));
        }
        let (flash, card, proof) = (finding(one, "flash")?, finding(one, "card")?, plain(one, "proof")?);
        found.push(Shared { two, flash, card, proof });
    }
    Ok(found)
}

/// What is known of these two, each with name and version. `None` if one of them is another version, however near.
#[must_use]
pub fn of<'a>(all: &'a [Shared], two: [(&str, &str); 2]) -> Option<&'a Shared> {
    let is = |(name, version): &(String, String), (n, v): (&str, &str)| name == n && version == v;
    all.iter().find(|s| {
        let [one, other] = &s.two;
        (is(one, two[0]) && is(other, two[1])) || (is(one, two[1]) && is(other, two[0]))
    })
}

fn table<'a>(from: &'a Toml, key: &str) -> Result<&'a Toml, ProfileError> {
    from.get(key).and_then(Value::as_table).ok_or_else(|| wrong(&format!("shared: {key}")))
}

fn firmware(from: &Toml, key: &str) -> Result<(String, String), ProfileError> {
    let one = table(from, key)?;
    Ok((plain(one, "name")?, plain(one, "version")?))
}

fn finding(from: &Toml, key: &str) -> Result<Finding, ProfileError> {
    let one = table(from, key)?;
    let from = match plain(one, "from")?.as_str() {
        "reader" => From::Reader,
        "emulator" => From::Emulator,
        "source" => From::Source,
        _ => return Err(wrong(&format!("shared: {key} is from reader, emulator or source"))),
    };
    Ok(Finding { text: plain(one, "text")?, from })
}
