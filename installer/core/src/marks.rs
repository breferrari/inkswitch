//! The mark with which a firmware says for which model it was built.
//!
//! It tells about the firmware and not about the reader. No mark says nothing.
use toml::{Table as Toml, Value};

use crate::models::plain;
use crate::profile::{wrong, ProfileError};

/// A text that the builds for one model have in them, as `profiles/models.toml` has it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    /// The text.
    pub text: String,
    /// Brand and name of the model.
    pub model: String,
    /// The file that it was seen in.
    pub seen: String,
}

/// Reads the marks of all models, those too that no picker shows.
///
/// # Errors
/// Names the first that does not fit: one that could be a part of a sentence or of a list, and one that is there twice.
pub fn marks(text: &str) -> Result<Vec<Mark>, ProfileError> {
    let all: Toml = text.parse().map_err(|e: toml::de::Error| wrong(e.message()))?;
    let mut marks: Vec<Mark> = Vec::new();
    for model in all.get("model").and_then(Value::as_array).ok_or_else(|| wrong("model"))? {
        let model = model.as_table().ok_or_else(|| wrong("model"))?;
        let name = format!("{} {}", plain(model, "brand")?, plain(model, "name")?);
        for mark in model.get("marks").map_or(Some(&Vec::new()), Value::as_array).ok_or_else(|| wrong("marks"))? {
            let mark = mark.as_table().ok_or_else(|| wrong("marks"))?;
            let mark = Mark { text: plain(mark, "text")?, model: name.clone(), seen: plain(mark, "seen")? };
            if mark.text.len() < 12 || mark.text.contains(' ') {
                return Err(wrong(&format!("{name}: {} is too common to be a mark", mark.text)));
            }
            if marks.iter().any(|other| other.text == mark.text) {
                return Err(wrong(&format!("the mark {} is there twice", mark.text)));
            }
            marks.push(mark);
        }
    }
    Ok(marks)
}

/// The mark of another model in this image, which ends where the image ends: behind it a slot can hold the rest of an earlier
/// firmware. `None` if the mark of `model` is there too, because then it was built for both.
#[must_use]
pub fn of_another<'a>(image: &[u8], marks: &'a [Mark], model: &str) -> Option<&'a Mark> {
    let found: Vec<&Mark> = marks.iter().filter(|mark| has(image, mark.text.as_bytes())).collect();
    if found.iter().any(|mark| mark.model == model) {
        return None;
    }
    found.first().copied()
}

/// Whether the text is there and ends there: with more of a name behind it, it is another one. What stands before it says
/// nothing, because a compiler puts texts right behind any other bytes.
fn has(image: &[u8], text: &[u8]) -> bool {
    let Some(first) = text.first() else { return false };
    let goes_on = |byte: Option<&u8>| byte.is_some_and(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'));
    let ends = |at: usize| image.get(at..).is_some_and(|rest| rest.starts_with(text) && !goes_on(rest.get(text.len())));
    image.iter().enumerate().any(|(at, byte)| byte == first && ends(at))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    const DATA: &str = r#"
[[model]]
brand = "Maker"
name = "One"
marks = [{ text = "BOARD-OF-V1:one;", seen = "a file" }, { text = "MAKERS_MODEL_1", seen = "another" }]
[[model]]
brand = "Maker"
name = "Two"
marks = [{ text = "MAKERS_MODEL_2", seen = "a file" }]
[[model]]
brand = "Maker"
name = "Three"
"#;

    fn found(image: &[u8]) -> Option<String> {
        of_another(image, &marks(DATA).unwrap(), "Maker One").map(|mark| mark.model.clone())
    }

    #[test]
    fn only_a_whole_mark_of_another_model_counts() {
        let two = Some("Maker Two".to_owned());
        for (image, says) in [
            (&b"..\0MAKERS_MODEL_2\0.."[..], &two),
            (b"..xMAKERS_MODEL_2\0..", &two),
            (b"MAKERS_MODEL_2", &two),
            (b"MAKERS_MODEL_2_Later\0MAKERS_MODEL_2\0", &two),
            (b"MAKERS_MODEL_2_Later\0", &None),
            (b"MAKERS_MODEL_21\0", &None),
            (b"MAKERS_MODEL_", &None),
            (b"BOARD-OF-V1:one;\0", &None),
            (b"MAKERS_MODEL_2\0BOARD-OF-V1:one;\0", &None),
            (b"MAKERS_MODEL_1\0MAKERS_MODEL_2\0", &None),
            (b"This is not for the Maker Two\0Two\0", &None),
            (b"", &None),
        ] {
            assert_eq!(&found(image), says, "{}", String::from_utf8_lossy(image));
        }
    }

    #[test]
    fn data_that_does_not_fit_is_named() {
        let with = |marks: &str| {
            let text = format!("{DATA}marks = {marks}");
            super::marks(&text).unwrap_err().to_string()
        };
        assert!(with(r#"[{ text = "MAKERS_MODEL_1", seen = "x" }]"#).contains("twice"));
        assert!(with(r#"[{ text = "Three", seen = "x" }]"#).contains("too common"));
        assert!(with(r#"[{ text = "Made for the Three", seen = "x" }]"#).contains("too common"));
        assert!(with(r#"[{ text = "MAKERS_MODEL_3" }]"#).contains("seen"));
        assert!(with(r#""MAKERS_MODEL_3""#).contains("marks"));
    }
}
