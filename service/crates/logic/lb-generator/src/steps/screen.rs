//! The screen and the window: a screen size real Chrome devices of the OS report (laptops lean to the smaller,
//! scaled screens, desktops to the larger unscaled ones), and a maximised window filling the available area.

use lb_api::common::geometry::Size;
use lb_api::methods::fingerprint::generate::DeviceClass;
use lb_catalog::Catalog;
use lb_catalog::records::screens::ScreenShare;
use lb_profile_schema::device::os::OsName;
use serde_json::{Value, json};

use crate::error::{GenerateResult, missing};
use crate::random::Draws;

fn leaning(screen: &ScreenShare, class: Option<DeviceClass>) -> f64 {
    let laptop_like = screen.dpr > 1.0 || screen.width <= 1440;
    match class {
        Some(DeviceClass::Laptop) if laptop_like => 3.0,
        Some(DeviceClass::Desktop) if !laptop_like => 3.0,
        _ => 1.0,
    }
}

/// Draws the primary screen.
pub fn screen<'a>(
    catalog: &'a Catalog,
    os: OsName,
    class: Option<DeviceClass>,
    wanted: Option<&Size>,
    draws: &mut Draws,
) -> GenerateResult<&'a ScreenShare> {
    let key = super::os::key(os);
    let set = catalog
        .screens
        .iter()
        .find(|s| s.os == os && s.id.0.starts_with(key))
        .ok_or_else(|| missing("screens", key))?;
    let weights: Vec<f64> = set
        .screens
        .iter()
        .map(|s| match wanted {
            Some(size) if size.width != s.width || size.height != s.height => 0.0,
            _ => s.share * leaning(s, class),
        })
        .collect();
    let index = draws
        .weighted(&weights)
        .ok_or_else(|| missing("a screen of the wanted size", key))?;
    Ok(&set.screens[index])
}

/// The `screens` and `window` parts of the model.
pub fn parts(os: OsName, screen: &ScreenShare, class: DeviceClass) -> (Value, Value) {
    let macos = os == OsName::Macos;
    let screens = json!([{
        "width": screen.width, "height": screen.height, "avail_width": screen.avail_width,
        "avail_height": screen.avail_height, "avail_top": screen.avail_top, "dpr": screen.dpr,
        "color_depth": screen.color_depth, "refresh_hz": 60, "gamut": if macos { "p3" } else { "srgb" },
        "internal": class == DeviceClass::Laptop,
    }]);
    let window = json!({
        "width": screen.avail_width, "height": screen.avail_height, "x": 0, "y": screen.avail_top,
        "frame": if macos { "macos" } else { "windows-11" }, "maximized": true,
    });
    (screens, window)
}
