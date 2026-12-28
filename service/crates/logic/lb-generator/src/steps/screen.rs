//! The screen and the window: a screen size real Chrome devices of the OS report, as often as computers of the class have
//! it, and a maximised window filling the available area, or one that this computer's monitor has room for.

use lb_api::common::geometry::Size;
use lb_api::methods::fingerprint::generate::DeviceClass;
use lb_catalog::records::cards::SoldIn;
use lb_catalog::records::screens::{BuiltInPanels, ScreenShare, is_of_size};
use lb_profile_schema::device::os::OsName;
use serde_json::{Value, json};

use crate::error::{GenerateResult, missing};
use crate::random::Draws;
use crate::steps::gpu::Choice;
use crate::steps::monitor::{Monitor, Showing};

/// The height of Windows 11's taskbar in CSS pixels, at every scale. The statistics hold Windows 10 too, whose taskbar
/// takes 40 (30 with small buttons), and a generated device is always Windows 11.
const TASKBAR: u32 = 48;
/// The least lines of a screen Windows 11 runs on. The statistics hold 800×600, the screen of a headless Chrome.
const LEAST_LINES: f64 = 720.0;

/// `screen` on the OS that is generated: without the taskbar, or whole where the taskbar hides itself.
fn on_the_os(os: OsName, screen: &ScreenShare) -> ScreenShare {
    let mut screen = screen.clone();
    if os == OsName::Windows && screen.avail_height < screen.height {
        screen.avail_height = screen.height.saturating_sub(TASKBAR);
    }
    screen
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
#[derive(Debug, Clone)]
pub struct Drawn {
    /// The screen.
    pub screen: ScreenShare,
    /// How this computer's monitor shows it.
    pub showing: Showing,
    /// Width and height a window has room for, in CSS pixels, where the monitor has less than the screen.
    room: Option<[u32; 2]>,
}

/// The `weights` of the screens that `monitor` shows as `wished`, or of those it shows whole when there are none.
fn shown_as(
    wished: Showing,
    monitor: &Monitor,
    screens: &[ScreenShare],
    weights: &[f64],
) -> Vec<f64> {
    let only = |showing: Showing| -> Vec<f64> {
        let kept = |screen| monitor.readable(screen) && monitor.shows(screen) == showing;
        let shares = screens.iter().zip(weights);
        shares
            .map(|(screen, weight)| if kept(screen) { *weight } else { 0.0 })
            .collect()
    };
    let shown = only(wished);
    if shown.iter().any(|weight| *weight > 0.0) {
        shown
    } else {
        only(Showing::Whole)
    }
}

/// Draws the primary screen, one the monitor of this computer can show; `sold` tells what the computers with the chosen
/// card had. A `wanted` size is taken as it is.
pub fn screen(
    from: &Choice<'_>,
    class: DeviceClass,
    wanted: Option<&Size>,
    sold: Option<&SoldIn>,
    draws: &mut Draws,
) -> GenerateResult<Drawn> {
    let os = from.os;
    let key = super::os::key(os);
    let mut sets = from.catalog.screens.iter();
    let set = sets
        .find(|s| s.os == os && s.id.0.starts_with(key))
        .ok_or_else(|| missing("screens", key))?;
    let screens: Vec<_> = set.screens.iter().map(|s| on_the_os(os, s)).collect();
    let common = |screen: &ScreenShare| match sold {
        _ if !runs_the_os(os, screen) => 0.0,
        Some(sold) if of_a_size(screen, &sold.no_screens) => 0.0,
        _ => weight(screen, class, set.built_in.as_ref()),
    };
    let weights: Vec<f64> = screens.iter().map(common).collect();
    let monitor = from
        .host
        .and_then(|host| Monitor::of(host, &screens, &weights));
    let wished = draws.weighted(&SHOWINGS.map(|(_, share)| share));
    let weights = match (wanted, &monitor, wished) {
        (Some(size), ..) => {
            let is = |s: &ScreenShare| size.width == s.width && size.height == s.height;
            let share = |s: &ScreenShare| if is(s) { s.share } else { 0.0 };
            screens.iter().map(share).collect()
        }
        (None, Some(monitor), Some(index)) => {
            shown_as(SHOWINGS[index].0, monitor, &screens, &weights)
        }
        _ => weights,
    };
    let index = draws
        .weighted(&weights)
        .ok_or_else(|| missing("a screen of the wanted size", key))?;
    let screen = screens[index].clone();
    let showing = monitor.map(|m| m.shows(&screen)).unwrap_or_default();
    let room = monitor.filter(|_| showing == Showing::Larger);
    let room = room.map(|m| m.room(&screen));
    Ok(Drawn {
        screen,
        showing,
        room,
    })
}

/// A window that is not maximised, within `room`.
fn beside_the_edges(room: [u32; 2], draws: &mut Draws) -> [u32; 4] {
    let [width, height] = room;
    let part = |of: u32, percent: u32| of * percent / 100;
    let wide = part(width, draws.between(78, 95));
    let high = part(height, draws.between(86, 97));
    let left = draws.between(0, width - wide);
    let top = draws.between(0, height - high);
    [left, top, wide, high]
}

/// The `screens` and `window` parts of the model.
pub fn parts(os: OsName, drawn: &Drawn, class: DeviceClass, draws: &mut Draws) -> (Value, Value) {
    let screen = &drawn.screen;
    let macos = os == OsName::Macos;
    // Chrome on Windows tells 30 bits where HDR is on and 24 everywhere else; the generated screens have it off.
    let color_depth = if macos { screen.color_depth } else { 24 };
    let screens = json!([{
        "width": screen.width, "height": screen.height, "avail_width": screen.avail_width,
        "avail_height": screen.avail_height, "avail_top": screen.avail_top, "dpr": screen.dpr,
        "color_depth": color_depth, "refresh_hz": 60, "gamut": if macos { "p3" } else { "srgb" },
        "internal": class == DeviceClass::Laptop,
    }]);
    let [left, top, width, height] = match drawn.room {
        Some(room) => beside_the_edges(room, draws),
        None => [0, 0, screen.avail_width, screen.avail_height],
    };
    let window = json!({
        "width": width, "height": height, "x": left, "y": i64::from(top) + i64::from(screen.avail_top),
        "frame": if macos { "macos" } else { "windows-11" }, "maximized": drawn.room.is_none(),
    });
    (screens, window)
}
