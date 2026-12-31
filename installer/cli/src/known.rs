//! What the project knows of readers and of firmwares: the files in `profiles/`, read and checked.

use inkswitch_core::models::{models, Model};
use inkswitch_core::releases::{releases, Firmware};
use inkswitch_core::{Profile, ProfileError};

/// The rules by which a firmware is told and named.
pub(crate) const FIRMWARES: &str = include_str!("../../../profiles/firmwares.txt");
const MODELS: &str = include_str!("../../../profiles/models.toml");
const RELEASES: &str = include_str!("../../../profiles/releases.toml");
/// The folder of each profile, its reader and its table.
const PROFILES: &[(&str, &str, &str)] = &include!(concat!(env!("OUT_DIR"), "/profiles.rs"));

/// The profile of each model that inkswitch works on.
///
/// # Errors
/// If one of them cannot be read.
pub fn profiles() -> Result<Vec<Profile>, ProfileError> {
    let known = readers()?;
    let works = |folder: &str| known.iter().any(|m| m.works() && m.support.folder() == Some(folder));
    PROFILES
        .iter()
        .filter(|(folder, ..)| works(folder))
        .map(|(_, profile, table)| Profile::parse(profile, table))
        .collect()
}

fn readers() -> Result<Vec<Model>, ProfileError> {
    models(MODELS, &PROFILES.iter().map(|(folder, ..)| *folder).collect::<Vec<_>>())
}

/// The firmwares that are known by name, with what was seen of them.
pub(crate) fn firmwares() -> Result<Vec<Firmware>, ProfileError> {
    let names: Vec<String> = readers()?.iter().map(Model::full_name).collect();
    releases(RELEASES, &names)
}
