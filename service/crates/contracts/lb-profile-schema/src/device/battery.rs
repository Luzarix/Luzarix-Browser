//! Battery.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The battery `navigator.getBattery()` reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum Battery {
    /// No battery: a desktop computer, reported as charging and full the way Chrome reports it.
    Absent(NoBattery),
    /// A laptop battery; the engine moves the level slowly from this start value, deterministically from the seed.
    Present(BatteryState),
}

impl Default for Battery {
    fn default() -> Self {
        Self::Absent(NoBattery::None)
    }
}

/// The literal `"none"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum NoBattery {
    /// No battery.
    #[default]
    None,
}

/// A battery's level and charging state when the profile starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BatteryState {
    /// Charge level in percent.
    #[schemars(range(min = 1, max = 100))]
    pub level_percent: u8,
    /// Connected to power.
    pub charging: bool,
}
