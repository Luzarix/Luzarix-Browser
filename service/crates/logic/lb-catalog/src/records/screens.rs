//! Screen sets: screens of an OS with their share among real devices.

use lb_profile_schema::catalog_ref::SetId;
use lb_profile_schema::device::os::OsName;
use serde::{Deserialize, Serialize};

use super::{Source, record};

/// One screen size.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScreenShare {
    /// Width in CSS pixels.
    pub width: u32,
    /// Height in CSS pixels.
    pub height: u32,
    /// Device pixel ratio.
    pub dpr: f64,
    /// `availWidth`.
    pub avail_width: u32,
    /// `availHeight` (the height without the taskbar or the menu bar and the Dock).
    pub avail_height: u32,
    /// `availTop`.
    pub avail_top: i32,
    /// `colorDepth`.
    pub color_depth: u8,
    /// Share among the devices of the source, 0–1.
    pub share: f64,
}

/// A screen set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScreenSetRecord {
    /// Id (`windows/chrome`).
    pub id: SetId,
    /// Version of its values.
    pub version: u32,
    /// Origin.
    pub source: Source,
    /// OS.
    pub os: OsName,
    /// The screens.
    pub screens: Vec<ScreenShare>,
}
record!(ScreenSetRecord);
