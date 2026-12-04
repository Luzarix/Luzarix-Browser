//! Installed fonts.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::catalog_ref::CatalogRef;

/// A font set of the catalogue: the font family names of an OS version and its language packs (names only).
pub type FontSet = CatalogRef;

/// A font family name, 1–128 characters.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct FontFamily(
    #[schemars(length(min = 1, max = 128), regex(pattern = r"^[^\r\n\t]+$"))] pub String,
);
