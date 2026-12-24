//! What the user set in the graphics driver's control panel (ADR 0012): the anisotropic filtering NVIDIA's driver
//! forces on every program. Most PCs keep the driver's default ("application-controlled"), which the profile says by
//! naming no setting. The share and the levels' weights are estimates (no public data): guides for players advise 16x,
//! the panel's "Quality" slider chooses 8x and "Balanced" 4x, 2x is only a menu entry.

use lb_catalog::driver::forces_filtering;
use lb_catalog::records::gpu::GpuSetRecord;
use serde_json::{Value, json};

use crate::random::Draws;

/// The share of PCs with an NVIDIA GPU whose driver forces a level (an estimate: one in twenty).
const FORCED: f64 = 0.05;
/// The levels of the control panel and how often each is the one forced.
const LEVELS: [(&str, f64); 4] = [("x2", 3.0), ("x4", 10.0), ("x8", 27.0), ("x16", 60.0)];

/// The `graphics_driver` of a device with `gpu`; `None`: the driver's defaults.
pub fn graphics_driver(gpu: &GpuSetRecord, draws: &mut Draws) -> Option<Value> {
    if !forces_filtering(gpu) || !draws.chance(FORCED) {
        return None;
    }
    let level = draws.weighted(&LEVELS.map(|(_, weight)| weight))?;
    Some(json!({"anisotropic_filtering": LEVELS[level].0}))
}
