//! Engine versions.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Version of an engine build: the four numbers of its Chromium version (`158.0.8127.107`). The claimed browser
/// version of a profile always equals it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct EngineVersion(
    #[schemars(regex(pattern = r"^[0-9]{1,4}\.[0-9]{1,4}\.[0-9]{1,6}\.[0-9]{1,6}$"))] pub String,
);

impl EngineVersion {
    /// The four numbers, or `None` when the text is not a version.
    pub fn parts(&self) -> Option<[u32; 4]> {
        let mut parts = [0u32; 4];
        let mut fields = self.0.split('.');
        for part in &mut parts {
            *part = fields.next()?.parse().ok()?;
        }
        fields.next().is_none().then_some(parts)
    }
}
