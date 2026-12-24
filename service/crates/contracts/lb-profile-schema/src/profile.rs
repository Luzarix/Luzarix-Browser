//! The profile file `profile.json`: identity, organisation and every section of the model.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::automation::Automation;
use crate::behavior::Behavior;
use crate::device::Device;
use crate::diagnostics::Diagnostics;
use crate::locale::Locale;
use crate::network::Network;
use crate::noise::Noise;
use crate::start::Start;
use crate::validation::FieldPath;

/// A browser profile (`profile.json`): the device model, the seed and the settings. Holds no secrets.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    /// Format tag, always `"lbp/1"`.
    pub schema: ProfileFormat,
    /// Stable identifier; the folder `profiles/<id>/` carries the same value.
    pub id: ProfileId,
    /// Name shown to the user.
    pub name: ProfileName,
    /// Free key-value labels for scripts and filters.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[schemars(extend("propertyNames" = { "pattern": LABEL_KEY_PATTERN }, "maxProperties" = 32))]
    pub labels: BTreeMap<LabelKey, LabelValue>,
    /// Folder in the manager; absent means the root.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<FolderName>,
    /// Tags for search and bulk actions.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(length(max = 32))]
    pub tags: Vec<Tag>,
    /// Colour mark in the manager.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<ProfileColor>,
    /// Free text notes.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    #[schemars(length(max = 10000))]
    pub notes: String,
    /// Grows by one on every saved change; a transfer file with a higher revision updates an imported profile.
    #[serde(default)]
    pub revision: u64,
    /// The device the profile presents to sites.
    pub device: Device,
    /// Languages, time zone and geolocation.
    #[serde(default)]
    pub locale: Locale,
    /// Proxy and UDP behaviour.
    #[serde(default)]
    pub network: Network,
    /// The profile's seed (its salt); the noise switches of older files are read and ignored (ADR 0010).
    pub noise: Noise,
    /// How input is delivered.
    #[serde(default)]
    pub behavior: Behavior,
    /// What happens when the profile starts.
    #[serde(default)]
    pub start: Start,
    /// Automation interfaces.
    #[serde(default)]
    pub automation: Automation,
    /// Switches for finding engine problems; empty in normal use.
    #[serde(default, skip_serializing_if = "Diagnostics::is_empty")]
    pub diagnostics: Diagnostics,
    /// Fields the user fixed by hand (ADR 0009): a tool that generates the model again keeps them, and
    /// so does the service when it gives a profile the fonts and voices of its exit's language.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(length(max = 64))]
    pub locks: Vec<FieldPath>,
}

/// Format tag of `profile.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
pub enum ProfileFormat {
    /// `lbp/1`.
    #[default]
    #[serde(rename = "lbp/1")]
    Lbp1,
}

/// Identifier of a profile (UUID).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct ProfileId(pub Uuid);

/// Name of a profile: 1–128 characters, no line breaks.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct ProfileName(
    #[schemars(length(min = 1, max = 128), regex(pattern = r"^[^\r\n\t]+$"))] pub String,
);

/// Name of a folder: 1–128 characters, no line breaks.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct FolderName(
    #[schemars(length(min = 1, max = 128), regex(pattern = r"^[^\r\n\t]+$"))] pub String,
);

/// A tag: 1–64 characters, no spaces at the ends, no line breaks.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct Tag(
    #[schemars(length(min = 1, max = 64), regex(pattern = r"^\S([^\r\n\t]*\S)?$"))] pub String,
);

/// Pattern of a label key.
const LABEL_KEY_PATTERN: &str = r"^[a-z0-9][a-z0-9_.-]{0,62}$";

/// Key of a label: lowercase letters, digits, `_`, `.`, `-`; starts with a letter or digit.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct LabelKey(#[schemars(regex(pattern = LABEL_KEY_PATTERN))] pub String);

/// Value of a label: up to 256 characters.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct LabelValue(#[schemars(length(max = 256))] pub String);

/// Colour mark of a profile in the manager.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum ProfileColor {
    Gray,
    Red,
    Orange,
    Yellow,
    Green,
    Teal,
    Blue,
    Purple,
    Pink,
}
