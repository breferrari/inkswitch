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

/// Every profile that this program was built with.
///
/// # Errors
/// If one of them cannot be read.
pub fn profiles() -> Result<Vec<Profile>, ProfileError> {
    PROFILES.iter().map(|(_, profile, table)| Profile::parse(profile, table)).collect()
}

/// The firmwares that are known by name, with what was seen of them.
pub(crate) fn firmwares() -> Result<Vec<Firmware>, ProfileError> {
    let folders: Vec<&str> = PROFILES.iter().map(|(folder, ..)| *folder).collect();
    let names: Vec<String> = models(MODELS, &folders)?.iter().map(Model::full_name).collect();
    releases(RELEASES, &names)
}
