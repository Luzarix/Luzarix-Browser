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

/// Panels that are built into laptops and tablets: a desktop does not have one of that size as its only screen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuiltInPanels {
    /// Their sizes in physical pixels, width and height.
    pub sizes: Vec<[u32; 2]>,
    /// Where this is known from.
    pub reference: String,
}

/// Whether a screen of `width` × `height` CSS pixels at the scale `dpr` has the `physical` size. A scaled size is rounded
/// to whole CSS pixels, so the physical one comes out up to a scale's worth beside.
pub fn is_of_size(width: u32, height: u32, dpr: f64, physical: [u32; 2]) -> bool {
    let near = |css: u32, wanted: u32| (f64::from(css) * dpr - f64::from(wanted)).abs() < dpr;
    near(width, physical[0]) && near(height, physical[1])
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
    /// Sizes of laptops and tablets.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub built_in: Option<BuiltInPanels>,
}
record!(ScreenSetRecord);
