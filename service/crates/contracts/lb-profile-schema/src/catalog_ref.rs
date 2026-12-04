//! References to catalogue sets, pinned by version.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A catalogue set (GPU, fonts, voices) pinned by version, so a catalogue update never changes the fingerprint of an
/// existing profile.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CatalogRef {
    /// Identifier of the set, for example `nvidia-rtx-3060-d3d11-win11` or `windows-11/en-US`.
    pub set: SetId,
    /// Version of the set's values, from 1.
    #[schemars(range(min = 1))]
    pub version: u32,
}

/// Identifier of a catalogue set: up to four `/`-separated parts of letters, digits, `.`, `_` and `-`.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct SetId(
    #[schemars(regex(
        pattern = r"^[a-z0-9][A-Za-z0-9._-]{0,63}(/[A-Za-z0-9][A-Za-z0-9._-]{0,63}){0,3}$"
    ))]
    pub String,
);
