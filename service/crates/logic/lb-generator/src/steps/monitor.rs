//! How the monitor of this computer shows the screen of a model. A window on the desktop is drawn there, so a profile
//! gets a screen the monitor can be: at another scale, where its windows still fill it. When the computers with such a
//! screen run out, a smaller or a larger one follows (ADR 0022).

use lb_catalog::records::screens::{ScreenShare, is_of_size};
use lb_platform::host::HostFacts;

/// The part of the computers whose screens are enough to choose from. Of screens that fewer have, one would tell the
/// profiles of this computer from others.
const LEAST_SHARE: f64 = 0.03;
/// The smallest scale against the one the user reads at: at a smaller one the browser's own text gets too small.
const READABLE: f64 = 0.8;

/// How well the monitor shows the screen of a model, the best first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Showing {
    /// A maximised window fills it. A monitor that is rare itself shows each screen so that it has room for.
    #[default]
    Whole,
    /// A maximised window leaves a part of it free.
    Smaller,
    /// It has no room for a maximised window.
    Larger,
}

/// The primary monitor of this computer.
#[derive(Debug, Clone, Copy)]
pub struct Monitor {
    /// Width and height in physical pixels.
    size: [u32; 2],
    /// The same without the taskbar.
    work_area: [u32; 2],
    /// Its scale.
    scale: f64,
    /// Few computers have a screen that fills it.
    rare: bool,
}

impl Monitor {
    /// The primary monitor of `host` among computers with `screens` as common as `weights`; `None` when it has room for
    /// too few of them, as the one of a server.
    pub fn of(host: &HostFacts, screens: &[ScreenShare], weights: &[f64]) -> Option<Self> {
        let of_host = &host.screens;
        let screen = of_host.iter().find(|s| s.primary).or(of_host.first())?;
        let physical = |css: u32| (f64::from(css) * screen.dpr).round() as u32;
        let mut monitor = Self {
            size: [screen.width, screen.height].map(physical),
            work_area: [screen.avail_width, screen.avail_height].map(physical),
            scale: screen.dpr,
            rare: false,
        };
        let part = |of: &dyn Fn(&ScreenShare) -> bool| {
            let shares = screens.iter().zip(weights);
            let kept = shares.filter(|(screen, _)| monitor.readable(screen) && of(screen));
            kept.map(|(_, weight)| weight).sum::<f64>() / weights.iter().sum::<f64>()
        };
        let filling = part(&|screen| monitor.holds(screen) && monitor.is(screen));
        let held = part(&|screen| monitor.holds(screen));
        monitor.rare = filling < LEAST_SHARE;
        (held >= LEAST_SHARE).then_some(monitor)
    }

    /// Whether the browser's own text is large enough at the scale of `screen`.
    pub fn readable(&self, screen: &ScreenShare) -> bool {
        screen.dpr >= self.scale * READABLE
    }

    /// The monitor at the scale of `screen`.
    fn is(&self, screen: &ScreenShare) -> bool {
        is_of_size(screen.width, screen.height, screen.dpr, self.size)
    }

    /// There is room for a maximised window of `screen`.
    fn holds(&self, screen: &ScreenShare) -> bool {
        let within = |css: u32, most: u32| f64::from(css) * screen.dpr < f64::from(most) + 1.0;
        within(screen.avail_width, self.work_area[0])
            && within(screen.avail_height, self.work_area[1])
    }

    /// How it shows `screen`.
    pub fn shows(&self, screen: &ScreenShare) -> Showing {
        match (self.holds(screen), self.rare || self.is(screen)) {
            (true, true) => Showing::Whole,
            (true, false) => Showing::Smaller,
            (false, _) => Showing::Larger,
        }
    }

    /// Width and height available to windows at the scale of `screen`, in CSS pixels.
    pub fn room(&self, screen: &ScreenShare) -> [u32; 2] {
        self.work_area
            .map(|pixels| (f64::from(pixels) / screen.dpr) as u32)
    }
}
