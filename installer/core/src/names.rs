//! A name to suggest for a firmware. `profiles/firmwares.txt` says what its lines mean.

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

/// The texts in quotes on each line that begins with `kind`.
fn quoted<'a>(rules: &'a str, kind: &'a str) -> impl Iterator<Item = Vec<&'a str>> {
    let lines = rules.lines().filter_map(move |l| l.strip_prefix(kind));
    lines.map(|l| l.split('"').skip(1).step_by(2).collect())
}
