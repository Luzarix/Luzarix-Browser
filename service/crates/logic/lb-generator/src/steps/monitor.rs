//! Which screens the monitor of this computer can show. A window on the desktop is drawn there, so a profile gets a
//! screen the monitor can be: at another scale, where its windows still fill it, else a smaller one (ADR 0022).

use lb_catalog::records::screens::{ScreenShare, is_of_size};
use lb_platform::host::HostFacts;

/// The least sizes to choose from. With fewer the profiles of one computer would have the same screen, and what a page
/// is told matters more than how much of the monitor a window fills.
const LEAST_SIZES: usize = 3;
/// The smallest scale against the one the user reads at: at a smaller one the browser's own text gets too small.
const READABLE: f64 = 0.8;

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

/// How many sizes the screens of `weights` above zero have that `shown` keeps.
fn sizes(screens: &[ScreenShare], weights: &[f64], shown: impl Fn(&ScreenShare) -> bool) -> usize {
    let mut sizes: Vec<(u32, u32)> = screens
        .iter()
        .zip(weights)
        .filter(|(screen, weight)| **weight > 0.0 && shown(screen))
        .map(|(screen, _)| (screen.width, screen.height))
        .collect();
    sizes.sort_unstable();
    sizes.dedup();
    sizes.len()
}

/// Leaves of `weights` those of the screens this computer's monitor can show: the ones that fill it, or all it has room
/// for, whichever gives enough sizes to choose from. A computer whose monitor shows too few, as a server's, keeps all.
pub fn prefer_shown(screens: &[ScreenShare], weights: &mut [f64], host: Option<&HostFacts>) {
    let Some(monitor) = host.and_then(Monitor::of) else {
        return;
    };
    let ways: [&dyn Fn(&ScreenShare) -> bool; 2] = [&|s| monitor.is(s), &|s| monitor.holds(s)];
    let Some(shown) = ways
        .into_iter()
        .find(|way| sizes(screens, weights, way) >= LEAST_SIZES)
    else {
        return;
    };
    for (screen, weight) in screens.iter().zip(weights) {
        if !shown(screen) {
            *weight = 0.0;
        }
    }
}
