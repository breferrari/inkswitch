//! A name to suggest for a firmware, and its version. `profiles/firmwares.txt` says what its lines mean.

/// `own` is the project's name in the app description, which is a library's for many firmwares.
pub(crate) fn suggest(own: Option<&str>, image: &[u8], rules: &str) -> Option<String> {
    let library = |name: &str| quoted(rules, "library ").any(|texts| texts.first() == Some(&name));
    if let Some(name) = own.filter(|n| !n.is_empty() && !library(n)) {
        return Some(name.to_owned());
    }
    let holds = |mark: &str| !mark.is_empty() && image.windows(mark.len()).any(|w| w == mark.as_bytes());
    quoted(rules, "version ").find_map(|texts| match texts.as_slice() {
        [name, mark] if holds(mark) => Some((*name).to_owned()),
        _ => None,
    })
}

/// The version of the firmware with this name, as the boot menu finds it. `own` is the project's name and the version in the
/// app description. The same search is in `common/src/isw_version.c`.
#[must_use]
pub fn version(name: &str, own: Option<(&str, &str)>, image: &[u8], rules: &str) -> Option<String> {
    let mark = quoted(rules, "version ").find_map(|texts| match texts.as_slice() {
        [first, mark, ..] if *first == name => Some((*mark).to_owned()),
        _ => None,
    });
    if let Some(mark) = mark.filter(|m| !m.is_empty()) {
        // Not the app description after all: for this firmware it is known to say something else.
        let behind = |at: usize| taken(image.get(at + mark.len()..)?);
        let found = image.windows(mark.len()).enumerate().filter(|(_, w)| *w == mark.as_bytes());
        return found.map(|(at, _)| at).find_map(behind);
    }
    let is_library = |name: &str| quoted(rules, "library ").any(|texts| texts.first() == Some(&name));
    own.filter(|(name, version)| !name.is_empty() && !version.is_empty() && !is_library(name)).map(|o| o.1.to_owned())
}

/// A version begins with a digit, or a "v" and a digit, and ends at a space or at anything that is not printable.
fn taken(bytes: &[u8]) -> Option<String> {
    let length = bytes.iter().take(33).position(|b| !(b'!'..=b'~').contains(b))?;
    let text = std::str::from_utf8(bytes.get(..length)?).ok()?;
    text.strip_prefix('v').unwrap_or(text).starts_with(|c: char| c.is_ascii_digit()).then(|| text.to_owned())
}

/// The texts in quotes on each line that begins with `kind`.
fn quoted<'a>(rules: &'a str, kind: &'a str) -> impl Iterator<Item = Vec<&'a str>> {
    let lines = rules.lines().filter_map(move |l| l.strip_prefix(kind));
    // A quote that is not closed gives nothing.
    lines.map(|l| {
        let parts: Vec<&str> = l.split('"').collect();
        parts.iter().skip(1).step_by(2).take((parts.len() - 1) / 2).copied().collect()
    })
}
