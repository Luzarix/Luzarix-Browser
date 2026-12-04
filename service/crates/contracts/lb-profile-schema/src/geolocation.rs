//! Geolocation setting and coordinates.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// What the Geolocation API reports once a site has the permission (the permission flow itself is Chrome's).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum Geolocation {
    /// `"auto"` (the centre of the exit IP's city with a random offset within the accuracy, pinned in `state.json`)
    /// or `"block"` (every request is denied).
    Mode(GeolocationMode),
    /// A position pinned by the user.
    Fixed(Coordinates),
}

impl Default for Geolocation {
    fn default() -> Self {
        Self::Mode(GeolocationMode::Auto)
    }
}

/// Geolocation without fixed coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum GeolocationMode {
    /// Resolved from the exit IP.
    #[default]
    Auto,
    /// Every request is denied.
    Block,
}

/// A geographic position.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Coordinates {
    /// Latitude in degrees.
    #[schemars(range(min = -90.0, max = 90.0))]
    pub latitude: f64,
    /// Longitude in degrees.
    #[schemars(range(min = -180.0, max = 180.0))]
    pub longitude: f64,
    /// Accuracy radius in metres.
    #[schemars(range(min = 1.0, max = 100000.0))]
    pub accuracy_m: f64,
}
