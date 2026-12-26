//! The screen and the window: a screen size real Chrome devices of the OS report (laptops lean to the smaller,
//! scaled screens, desktops to the larger unscaled ones), and a maximised window filling the available area.

use lb_api::common::geometry::Size;
use lb_api::methods::fingerprint::generate::DeviceClass;
use lb_catalog::Catalog;
use lb_catalog::records::cards::SoldIn;
use lb_catalog::records::screens::ScreenShare;
use lb_profile_schema::device::os::OsName;
use serde_json::{Value, json};

use crate::error::{GenerateResult, missing};
use crate::random::Draws;

/// The height of Windows 11's taskbar in CSS pixels, at every scale. The statistics hold Windows 10 too, whose taskbar
/// takes 40 (30 with small buttons), and a generated device is always Windows 11.
const TASKBAR: u32 = 48;
/// The least lines of a screen Windows 11 runs on. The statistics hold 800×600, the screen of a headless Chrome.
const LEAST_LINES: f64 = 720.0;

/// The height a page sees as available: without the taskbar, or the whole height where the taskbar hides itself.
fn available_height(os: OsName, screen: &ScreenShare) -> u32 {
    if os == OsName::Windows && screen.avail_height < screen.height {
        screen.height.saturating_sub(TASKBAR)
    } else {
        screen.avail_height
    }
}

fn runs_the_os(os: OsName, screen: &ScreenShare) -> bool {
    os != OsName::Windows || f64::from(screen.height) * screen.dpr >= LEAST_LINES
}

fn leaning(screen: &ScreenShare, class: Option<DeviceClass>) -> f64 {
    let laptop_like = screen.dpr > 1.0 || screen.width <= 1440;
    match class {
        Some(DeviceClass::Laptop) if laptop_like => 3.0,
        Some(DeviceClass::Desktop) if !laptop_like => 3.0,
        _ => 1.0,
    }
}

/// The screen is of a size, in physical pixels, that computers with the chosen card were not sold with. A scaled size is
/// rounded to whole CSS pixels, so the physical one comes out up to a scale's worth beside.
fn never_sold(sold: Option<&SoldIn>, screen: &ScreenShare) -> bool {
    let near = |css: u32, physical: u32| {
        (f64::from(css) * screen.dpr - f64::from(physical)).abs() < screen.dpr
    };
    sold.is_some_and(|sold| {
        sold.no_screens
            .iter()
            .any(|[width, height]| near(screen.width, *width) && near(screen.height, *height))
    })
}

/// Draws the primary screen; `sold` tells what the computers with the chosen card had. A `wanted` size is taken as it is.
pub fn screen<'a>(
    catalog: &'a Catalog,
    os: OsName,
    class: Option<DeviceClass>,
    wanted: Option<&Size>,
    sold: Option<&SoldIn>,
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
            None if !runs_the_os(os, s) || never_sold(sold, s) => 0.0,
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
    let avail_height = available_height(os, screen);
    let screens = json!([{
        "width": screen.width, "height": screen.height, "avail_width": screen.avail_width,
        "avail_height": avail_height, "avail_top": screen.avail_top, "dpr": screen.dpr,
        "color_depth": screen.color_depth, "refresh_hz": 60, "gamut": if macos { "p3" } else { "srgb" },
        "internal": class == DeviceClass::Laptop,
    }]);
    let window = json!({
        "width": screen.avail_width, "height": avail_height, "x": 0, "y": screen.avail_top,
        "frame": if macos { "macos" } else { "windows-11" }, "maximized": true,
    });
    (screens, window)
}
