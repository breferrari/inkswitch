//! The readers that an owner can pick from, as `profiles/models.toml` has them.

use toml::{Table as Toml, Value};

use crate::profile::{string, wrong, ProfileError};
use crate::shape::{self, Shape};

/// One model of reader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Model {
    /// Who makes it, as its owner reads it.
    pub brand: String,
    /// Its name, without the brand.
    pub name: String,
    /// What inkswitch can do for it.
    pub support: Support,
    /// The brand's logo, if its owner gave one and its use was checked.
    pub logo: Option<Logo>,
    /// How it looks from the front, if that is known.
    pub shape: Option<Shape>,
}

/// Whether inkswitch works on a model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Support {
    /// It works, by the profile in this folder of `profiles/`.
    Profile {
        /// The folder's name.
        folder: String,
        /// The models that pass the same checks.
        mixed_up_with: Vec<MixedUp>,
    },
    /// Not yet.
    NotYet {
        /// Why not.
        why: String,
        /// The folder of its profile, if it has one already.
        folder: Option<String>,
    },
    /// Never, because its boot region must not be written. It is not shown.
    Never(String),
}

impl Support {
    /// The folder of the profile in `profiles/`, also of a model that inkswitch does not work on yet.
    #[must_use]
    pub fn folder(&self) -> Option<&str> {
        match self {
            Self::Profile { folder, .. } => Some(folder),
            Self::NotYet { folder, .. } => folder.as_deref(),
            Self::Never(_) => None,
        }
    }
}

/// Another model that no check tells from this one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MixedUp {
    /// Its name. The brand is the same.
    pub model: String,
    /// What to ask the owner.
    pub question: String,
    /// What the page can read that settles it, if anything was found.
    pub reads: Option<String>,
}

/// A logo and why it may be shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Logo {
    /// The name of the file.
    pub file: String,
    /// Where its owner has it.
    pub from: String,
    /// What allows its use, in one ink too.
    pub allowed_by: String,
}

impl Model {
    /// Brand and name, as the other files of `profiles/` name a model.
    #[must_use]
    pub fn full_name(&self) -> String {
        format!("{} {}", self.brand, self.name)
    }

    /// Whether inkswitch works on it.
    #[must_use]
    pub fn works(&self) -> bool {
        matches!(self.support, Support::Profile { .. })
    }
}

/// Reads the models that a picker shows: brands and then their models, what works first, and then A to Z.
/// `profiles` are the folders that hold a profile.
///
/// # Errors
/// Names the first model that does not fit: one twice, one without a word on its support, one with a profile that does
/// not exist or whose boot region must not be written, or one that is mixed up with a model that is not there.
pub fn models(text: &str, profiles: &[&str]) -> Result<Vec<Model>, ProfileError> {
    let all: Toml = text.parse().map_err(|e: toml::de::Error| wrong(e.message()))?;
    let mut models: Vec<Model> = Vec::new();
    for value in all.get("model").and_then(Value::as_array).ok_or_else(|| wrong("model"))? {
        let model = read(value.as_table().ok_or_else(|| wrong("model"))?)?;
        if models.iter().any(|m| m.full_name() == model.full_name()) {
            return Err(wrong(&format!("{} is there twice", model.full_name())));
        }
        models.push(model);
    }
    for model in &models {
        if let Some(folder) = model.support.folder().filter(|folder| !profiles.contains(folder)) {
            return Err(wrong(&format!("{} names the profile {folder}, which is not there", model.full_name())));
        }
        let Support::Profile { mixed_up_with, .. } = &model.support else { continue };
        for other in mixed_up_with {
            if other.model == model.name || !models.iter().any(|m| m.brand == model.brand && m.name == other.model) {
                return Err(wrong(&format!(
                    "{} is mixed up with {}, which is not there",
                    model.full_name(),
                    other.model
                )));
            }
        }
    }
    models.retain(|m| !matches!(m.support, Support::Never(_)));
    let brand_works: Vec<String> = models.iter().filter(|m| m.works()).map(|m| m.brand.clone()).collect();
    models
        .sort_by_key(|m| (!brand_works.contains(&m.brand), m.brand.to_lowercase(), !m.works(), m.name.to_lowercase()));
    Ok(models)
}

fn read(table: &Toml) -> Result<Model, ProfileError> {
    let (brand, name) = (plain(table, "brand")?, plain(table, "name")?);
    let bad = |what: &str| wrong(&format!("{brand} {name}: {what}"));
    let one = |key: &str| table.contains_key(key).then(|| plain(table, key)).transpose();
    let mixed = table.get("mixed_up_with").and_then(Value::as_array);
    let support = match (one("profile")?, one("why_not")?, one("never")?) {
        (Some(folder), None, None) => Support::Profile { folder, mixed_up_with: mixed_up(mixed)? },
        (folder, Some(why), None) => Support::NotYet { why, folder },
        (None, None, Some(why)) => Support::Never(why),
        (Some(_), _, Some(_)) => return Err(bad("its boot region must not be written, so it gets no profile")),
        _ => return Err(bad("it needs one of profile, why_not and never")),
    };
    if mixed.is_some() && !matches!(support, Support::Profile { .. }) {
        return Err(bad("only one that works can be mixed up"));
    }
    let logo = table.get("logo").map(|logo| {
        let logo = logo.as_table().ok_or_else(|| bad("logo"))?;
        Ok(Logo { file: plain(logo, "file")?, from: plain(logo, "from")?, allowed_by: plain(logo, "allowed_by")? })
    });
    let shape = table.get("shape").map(|shape| {
        let shape = shape.as_table().ok_or_else(|| bad("shape"))?;
        shape::shape(shape).map_err(|e| bad(&e.to_string()))
    });
    Ok(Model { support, logo: logo.transpose()?, shape: shape.transpose()?, brand, name })
}

fn mixed_up(others: Option<&Vec<Value>>) -> Result<Vec<MixedUp>, ProfileError> {
    let read = |other: &Value| {
        let other = other.as_table().ok_or_else(|| wrong("mixed_up_with"))?;
        let reads = other.contains_key("reads").then(|| plain(other, "reads")).transpose()?;
        Ok(MixedUp { model: plain(other, "model")?, question: plain(other, "question")?, reads })
    };
    others.map_or_else(|| Ok(Vec::new()), |all| all.iter().map(read).collect())
}

/// A text of one line that is not empty.
pub(crate) fn plain(table: &Toml, key: &str) -> Result<String, ProfileError> {
    string(table, key).and_then(|text| {
        let fits = !text.trim().is_empty() && !text.chars().any(char::is_control) && text.trim() == text;
        if fits {
            Ok(text)
        } else {
            Err(wrong(key))
        }
    })
}
