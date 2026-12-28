//! The screen and the window: a screen size real Chrome devices of the OS report, as often as computers of the class have
//! it, and a maximised window filling the available area.

use lb_api::common::geometry::Size;
use lb_api::methods::fingerprint::generate::DeviceClass;
use lb_catalog::records::cards::SoldIn;
use lb_catalog::records::screens::{BuiltInPanels, ScreenShare, is_of_size};
use lb_profile_schema::device::os::OsName;
use serde_json::{Value, json};

use crate::error::{GenerateResult, missing};
use crate::random::Draws;
use crate::steps::gpu::Choice;
use crate::steps::monitor::{self, Showing};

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

fn of_a_size(screen: &ScreenShare, sizes: &[[u32; 2]]) -> bool {
    sizes
        .iter()
        .any(|size| is_of_size(screen.width, screen.height, screen.dpr, *size))
}

/// The part of the computers with this screen that are desktops. The statistics hold both kinds together; what tells them
/// apart is the scale, which the OS recommends by the density of the panel: a monitor of 1920×1080 is shown at 100 %, the
/// same panel of a laptop at 125 or 150 %. Panels higher than 16:9 at a scale are those of laptops, and some of them no
/// desktop has as its only screen (`built_in`).
fn desktops_among(screen: &ScreenShare, built_in: Option<&BuiltInPanels>) -> f64 {
    let scaled = screen.dpr > 1.0;
    let wide = f64::from(screen.width) / f64::from(screen.height) > 1.7;
    let lines = f64::from(screen.height) * screen.dpr;
    match (scaled, wide) {
        _ if built_in.is_some_and(|panels| of_a_size(screen, &panels.sizes)) => 0.0,
        (true, false) => 0.03,
        (true, true) if lines < 1200.0 => 0.06,
        (false, true) if lines < 800.0 => 0.1,
        (false, _) if lines >= 1400.0 => 0.95,
        _ => 0.65,
    }
}

/// How common the screen is among computers of the class.
fn weight(screen: &ScreenShare, class: DeviceClass, built_in: Option<&BuiltInPanels>) -> f64 {
    let desktops = desktops_among(screen, built_in);
    screen.share
        * match class {
            DeviceClass::Desktop => desktops,
            DeviceClass::Laptop => 1.0 - desktops,
        }
}

/// Of eight models six have a screen the monitor shows whole. [`crate::distinct()`] takes one of the others when the
/// computers with such a screen run out.
const SHOWINGS: [(Showing, f64); 3] = [
    (Showing::Whole, 6.0),
    (Showing::Smaller, 1.0),
    (Showing::Larger, 1.0),
];

/// A drawn screen.
#[derive(Debug, Clone, Copy)]
pub struct Drawn<'a> {
    /// The screen.
    pub screen: &'a ScreenShare,
    /// How this computer's monitor shows it.
    pub showing: Showing,
}

/// Draws the primary screen, one the monitor of this computer can show; `sold` tells what the computers with the chosen
/// card had. A `wanted` size is taken as it is.
pub fn screen<'a>(
    from: &Choice<'a>,
    class: DeviceClass,
    wanted: Option<&Size>,
    sold: Option<&SoldIn>,
    draws: &mut Draws,
) -> GenerateResult<Drawn<'a>> {
    let os = from.os;
    let key = super::os::key(os);
    let set = from
        .catalog
        .screens
        .iter()
        .find(|s| s.os == os && s.id.0.starts_with(key))
        .ok_or_else(|| missing("screens", key))?;
    let weights: Vec<f64> = set
        .screens
        .iter()
        .map(|s| match wanted {
            Some(size) if size.width != s.width || size.height != s.height => 0.0,
            Some(_) => s.share,
            None if !runs_the_os(os, s) => 0.0,
            None if sold.is_some_and(|sold| of_a_size(s, &sold.no_screens)) => 0.0,
            None => weight(s, class, set.built_in.as_ref()),
        })
        .collect();
    let wished = draws.weighted(&SHOWINGS.map(|(_, share)| share));
    let (weights, showing) = match wished {
        Some(index) if wanted.is_none() => {
            monitor::shown(&set.screens, weights, from.host, SHOWINGS[index].0)
        }
        _ => (weights, Showing::Whole),
    };
    let index = draws
        .weighted(&weights)
        .ok_or_else(|| missing("a screen of the wanted size", key))?;
    Ok(Drawn {
        screen: &set.screens[index],
        showing,
    })
}

/// The `screens` and `window` parts of the model.
pub fn parts(os: OsName, screen: &ScreenShare, class: DeviceClass) -> (Value, Value) {
    let macos = os == OsName::Macos;
    // Chrome on Windows tells 30 bits where HDR is on and 24 everywhere else; the generated screens have it off.
    let color_depth = if macos { screen.color_depth } else { 24 };
    let avail_height = available_height(os, screen);
    let screens = json!([{
        "width": screen.width, "height": screen.height, "avail_width": screen.avail_width,
        "avail_height": avail_height, "avail_top": screen.avail_top, "dpr": screen.dpr,
        "color_depth": color_depth, "refresh_hz": 60, "gamut": if macos { "p3" } else { "srgb" },
        "internal": class == DeviceClass::Laptop,
    }]);
    let window = json!({
        "width": screen.avail_width, "height": avail_height, "x": 0, "y": screen.avail_top,
        "frame": if macos { "macos" } else { "windows-11" }, "maximized": true,
    });
    (screens, window)
}
