//! The readers and the firmwares of `profiles/`, read and checked.

use inkswitch_core::marks::{self, Mark};
use inkswitch_core::models::{self, Support};
use inkswitch_core::releases::{self, Channel};
use inkswitch_core::shared::{self, Shared};
use inkswitch_core::Profile;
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
    pub questions: Vec<Doubt>,
}

/// A question that tells a reader from another one.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug, Clone)]
pub struct Doubt {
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
    Ok(firmwares()?.into_iter().map(firmware).collect())
}

pub(crate) fn firmwares() -> Result<Vec<releases::Firmware>, String> {
    let names: Vec<String> = checked()?.iter().map(models::Model::full_name).collect();
    releases::releases(RELEASES, &names).map_err(|e| e.to_string())
}

/// What is known of the settings that two firmwares share.
pub(crate) fn shared(known: &[releases::Firmware]) -> Result<Vec<Shared>, String> {
    let names: Vec<&str> = known.iter().map(|f| f.name.as_str()).collect();
    shared::shared(RELEASES, &names).map_err(|e| e.to_string())
}

/// The marks of all models.
pub(crate) fn marks() -> Result<Vec<Mark>, String> {
    marks::marks(MODELS).map_err(|e| e.to_string())
}

/// The profile of a model that works.
pub(crate) fn profile(brand: &str, name: &str) -> Result<Profile, String> {
    let model = checked()?.into_iter().find(|m| m.brand == brand && m.name == name);
    let Some(Support::Profile { folder, .. }) = model.map(|m| m.support) else {
        return Err(format!("inkswitch does not work on the {brand} {name}"));
    };
    let of = PROFILES.iter().find(|(name, ..)| *name == folder).ok_or("a profile is missing")?;
    Profile::parse(of.1, of.2).map_err(|e| e.to_string())
}

fn checked() -> Result<Vec<models::Model>, String> {
    let folders: Vec<&str> = PROFILES.iter().map(|(folder, ..)| *folder).collect();
    models::models(MODELS, &folders).map_err(|e| e.to_string())
}

fn model(from: models::Model) -> Model {
    let works = from.works();
    let (why_not, questions) = match from.support {
        Support::Profile { mixed_up_with, .. } => {
            (None, mixed_up_with.into_iter().map(|m| Doubt { model: m.model, text: m.question }).collect())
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
