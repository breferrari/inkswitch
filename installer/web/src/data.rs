//! The readers and the firmwares of `profiles/`, read and checked.

use inkswitch_core::models::{self, Support};
use inkswitch_core::releases::{self, Channel};
use wasm_bindgen::prelude::wasm_bindgen;

const MODELS: &str = include_str!("../../../profiles/models.toml");
const RELEASES: &str = include_str!("../../../profiles/releases.toml");
/// The folder of each profile, its reader and its table.
const PROFILES: &[(&str, &str, &str)] = &include!(concat!(env!("OUT_DIR"), "/profiles.rs"));

/// A reader that an owner can pick, or see.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug, Clone)]
pub struct Model {
    /// Who makes it.
    pub brand: String,
    /// Its name, without the brand.
    pub name: String,
    /// Whether inkswitch works on it.
    pub works: bool,
    /// Why not, if it does not.
    pub why_not: Option<String>,
    /// What the owner has to answer, because no check tells the readers apart.
    pub questions: Vec<Question>,
}

/// A question that tells a reader from another one.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug, Clone)]
pub struct Question {
    /// The other model of the same brand.
    pub model: String,
    /// The question.
    pub text: String,
}

/// A firmware that an owner can choose by name.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug, Clone)]
pub struct Firmware {
    /// What the boot menu will call it.
    pub name: String,
    /// The address of its project.
    pub project: String,
    /// Whether it is a build of the night and not a release.
    pub nightly: bool,
    /// The versions that were seen under inkswitch, as the data has them.
    pub seen: Vec<String>,
}

/// The readers in the order to show them: what works first, and then A to Z.
///
/// # Errors
/// If the data does not fit. A test holds that it does.
#[wasm_bindgen]
pub fn models() -> Result<Vec<Model>, String> {
    Ok(checked()?.into_iter().map(model).collect())
}

/// The known firmwares, in the order of the data.
///
/// # Errors
/// If the data does not fit. A test holds that it does.
#[wasm_bindgen]
pub fn releases() -> Result<Vec<Firmware>, String> {
    let names: Vec<String> = checked()?.iter().map(models::Model::full_name).collect();
    let all = releases::releases(RELEASES, &names).map_err(|e| e.to_string())?;
    Ok(all.into_iter().map(firmware).collect())
}

fn checked() -> Result<Vec<models::Model>, String> {
    let folders: Vec<&str> = PROFILES.iter().map(|(folder, ..)| *folder).collect();
    models::models(MODELS, &folders).map_err(|e| e.to_string())
}

fn model(from: models::Model) -> Model {
    let works = from.works();
    let (why_not, questions) = match from.support {
        Support::Profile { mixed_up_with, .. } => {
            (None, mixed_up_with.into_iter().map(|m| Question { model: m.model, text: m.question }).collect())
        }
        Support::NotYet(why) | Support::Never(why) => (Some(why), Vec::new()),
    };
    Model { brand: from.brand, name: from.name, works, why_not, questions }
}

fn firmware(from: releases::Firmware) -> Firmware {
    Firmware {
        name: from.name,
        project: from.project,
        nightly: from.channel == Channel::Nightly,
        seen: from.seen.into_iter().map(|s| s.version).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_gets_the_readers_with_those_that_work_first() {
        let all = models().unwrap();
        assert!(all[0].works && all[0].why_not.is_none() && !all[0].questions.is_empty());
        assert!(all.iter().all(|m| m.works != m.why_not.is_some()));
        assert!(all.iter().any(|m| !m.works));
    }

    #[test]
    fn the_page_gets_two_releases_for_its_drawn_menu() {
        let all = releases().unwrap();
        assert!(all.iter().filter(|f| !f.nightly && !f.seen.is_empty()).count() >= 2);
        assert!(all.iter().all(|f| f.project.starts_with("https://")));
    }
}
