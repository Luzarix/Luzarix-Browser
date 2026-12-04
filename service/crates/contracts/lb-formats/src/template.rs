//! The fingerprint template: a profile's passport without any site data, as one line of text `lbm1:…`.

use lb_profile_schema::Device;
use lb_profile_schema::behavior::Behavior;
use lb_profile_schema::locale::Locale;
use lb_profile_schema::noise::Noise;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Prefix of a template string; the rest is base64url (no padding) of the zstd-compressed JSON of a
/// [`FingerprintTemplate`].
pub const TEMPLATE_PREFIX: &str = "lbm1:";

/// What a template carries: "the same computer", clean, without sessions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FingerprintTemplate {
    /// Always `"lbm/1"`.
    pub format: TemplateFormat,
    /// The device model.
    pub device: Device,
    /// Seed and noise switches.
    pub noise: Noise,
    /// Locale settings (pinned values stay pinned).
    pub locale: Locale,
    /// Input behaviour.
    pub behavior: Behavior,
}

/// Format tag of a template.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
pub enum TemplateFormat {
    /// `lbm/1`.
    #[default]
    #[serde(rename = "lbm/1")]
    Lbm1,
}
