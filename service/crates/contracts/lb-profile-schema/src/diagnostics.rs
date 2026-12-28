//! Switches for finding engine problems.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Diagnostic switches. A disabled surface gets the engine's native value, which breaks the fingerprint: this is for
/// bisecting an engine problem only, and the validator reports it as an error.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Diagnostics {
    /// Surfaces the engine leaves native.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disabled_surfaces: Vec<Surface>,
}

impl Diagnostics {
    /// `true` when no switch is set (the section is then left out of the file).
    pub fn is_empty(&self) -> bool {
        self.disabled_surfaces.is_empty()
    }
}

/// A fingerprint surface of the surface register (`docs/reference/surfaces.md`, same order).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum Surface {
    UserAgent,
    ClientHints,
    Hardware,
    Screen,
    Timezone,
    Locale,
    Geolocation,
    Webgl,
    Webgpu,
    Canvas,
    Audio,
    Fonts,
    ClientRects,
    Voices,
    MediaDevices,
    MediaCapabilities,
    Eme,
    Webrtc,
    NetworkInformation,
    StorageQuota,
    Battery,
    Keyboard,
    Touch,
    MediaQueries,
    NativeTheme,
    Permissions,
    Plugins,
    AutomationSignals,
    Tls,
    Clipboard,
    Timers,
}
