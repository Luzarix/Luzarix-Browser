//! Which screens the monitor of this computer can show. A window on the desktop is drawn there, so a profile gets a
//! screen the monitor can be: at another scale, where its windows still fill it. When the computers with such a screen
//! run out, a smaller or a larger one follows (ADR 0022).

use std::collections::BTreeSet;

use lb_catalog::records::screens::{ScreenShare, is_of_size};
use lb_platform::host::HostFacts;

/// The least sizes to choose from. With fewer the profiles of one computer would have the same screen, and what a page
/// is told matters more than how much of the monitor a window fills.
const LEAST_SIZES: usize = 3;
/// The smallest scale against the one the user reads at: at a smaller one the browser's own text gets too small.
const READABLE: f64 = 0.8;

/// How this computer's monitor shows the screen of a model, the best first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Showing {
    /// As well as it can: a window fills it, or where too few screens do, it has room for the screen.
    #[default]
    Whole,
    /// A window leaves a part of it free, which those of other models fill.
    Smaller,
    /// A window is never as large as the screen.
    Larger,
}

/// The primary monitor.
#[derive(Debug, Clone, Copy)]
struct Monitor {
    /// Width and height in physical pixels.
    size: [u32; 2],
    /// Its scale.
    scale: f64,
}

impl Monitor {
    fn of(host: &HostFacts) -> Option<Self> {
        let screens = &host.screens;
        let screen = screens.iter().find(|s| s.primary).or(screens.first())?;
        let physical = |css: u32| (f64::from(css) * screen.dpr).round() as u32;
        Some(Self {
            size: [physical(screen.width), physical(screen.height)],
            scale: screen.dpr,
        })
    }

    fn readable(&self, screen: &ScreenShare) -> bool {
        screen.dpr >= self.scale * READABLE
    }

    /// The monitor at the scale of `screen`.
    fn is(&self, screen: &ScreenShare) -> bool {
        self.readable(screen) && is_of_size(screen.width, screen.height, screen.dpr, self.size)
    }

    /// `screen` has room on the monitor.
    fn holds(&self, screen: &ScreenShare) -> bool {
        let fits = |css: u32, most: u32| f64::from(css) * screen.dpr < f64::from(most) + screen.dpr;
        self.readable(screen)
            && fits(screen.width, self.size[0])
            && fits(screen.height, self.size[1])
    }
}

/// `weights` with zeros for the screens that `kept` leaves out.
fn only(screens: &[ScreenShare], weights: &[f64], kept: impl Fn(&ScreenShare) -> bool) -> Vec<f64> {
    let weigh = |(screen, weight): (&ScreenShare, &f64)| if kept(screen) { *weight } else { 0.0 };
    screens.iter().zip(weights).map(weigh).collect()
}

/// Whether the screens of `weights` above zero have enough sizes to choose from.
fn enough(screens: &[ScreenShare], weights: &[f64]) -> bool {
    let sizes: BTreeSet<(u32, u32)> = screens
        .iter()
        .zip(weights)
        .filter(|(_, weight)| **weight > 0.0)
        .map(|(screen, _)| (screen.width, screen.height))
        .collect();
    sizes.len() >= LEAST_SIZES
}

/// The `weights` of the screens this computer's monitor shows as `wished`, if there are any, and how it shows them. The
/// best are the screens that fill it, or else all it has room for, whichever have enough sizes. A computer whose
/// monitor has room for too few, as a server's, keeps all.
pub fn shown(
    screens: &[ScreenShare],
    weights: Vec<f64>,
    host: Option<&HostFacts>,
    wished: Showing,
) -> (Vec<f64>, Showing) {
    let Some(monitor) = host.and_then(Monitor::of) else {
        return (weights, Showing::Whole);
    };
    let filling = only(screens, &weights, |screen| monitor.is(screen));
    let held = only(screens, &weights, |screen| monitor.holds(screen));
    let fills = enough(screens, &filling);
    if !fills && !enough(screens, &held) {
        return (weights, Showing::Whole);
    }
    let others = match wished {
        Showing::Whole => Vec::new(),
        Showing::Smaller if !fills => Vec::new(),
        Showing::Smaller => only(screens, &held, |screen| !monitor.is(screen)),
        Showing::Larger => only(screens, &weights, |screen| {
            monitor.readable(screen) && !monitor.holds(screen)
        }),
    };
    if others.iter().any(|weight| *weight > 0.0) {
        (others, wished)
    } else {
        (if fills { filling } else { held }, Showing::Whole)
    }
}
