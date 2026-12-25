//! Natural input of running profiles: where each profile's pointer is, how many schedules it has played, and the
//! schedule of an action (`lb-humanize`) from the profile's behaviour — so the engine plays timed events itself and a
//! click always follows a move to its point.
//!
//! The habits of the hand are the profile's (its seed); each single movement is drawn anew in every run: nobody moves
//! twice alike, and a site that knows the profile would see the same path again.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use lb_api::common::input::Modifier;
use lb_humanize::noise::Noise;
use lb_humanize::{Point, Preset, Schedule, ScrollDevice};
use lb_profile_schema::Profile;
use lb_profile_schema::ProfileId;
use lb_profile_schema::Seed;
use lb_profile_schema::device::battery::Battery;
use lb_profile_schema::device::os::OsName;
use lb_profile_schema::resolved::Resolved;

use super::model::keyboard_of;

/// How far above the page the pointer starts: over the toolbar, where the address was typed.
const TOOLBAR_PX: f64 = 50.0;

/// The pointer of one profile.
#[derive(Debug, Clone)]
struct PointerState {
    at: Point,
    /// When it last moved; `None` before its first move.
    moved: Option<Instant>,
    /// What the movements of this run are drawn from.
    draws: Seed,
    schedules: u64,
}

impl PointerState {
    /// The pointer of a profile that started: over the toolbar of a window `width` px wide.
    fn begin(width: u32) -> PointerState {
        let mut bytes = [0; Seed::LEN];
        getrandom::fill(&mut bytes).expect("the system's random source");
        let draws = Seed::from_bytes(bytes);
        let across = Noise::from_seed(&draws).between(0.15, 0.7);
        PointerState {
            at: Point::at((f64::from(width) * across).round(), -TOOLBAR_PX),
            moved: None,
            draws,
            schedules: 0,
        }
    }
}

/// The pointers of the running profiles.
#[derive(Debug, Default)]
pub(crate) struct Pointers {
    states: Mutex<HashMap<ProfileId, PointerState>>,
}

/// What a schedule is built from.
#[derive(Debug, Clone)]
pub(crate) struct InputContext {
    pub(crate) preset: Preset,
    pub(crate) scroll: ScrollDevice,
    /// Width of the profile's window.
    pub(crate) width: u32,
    pub(crate) layout: String,
    /// The modifier of shortcuts (copy, select all).
    pub(crate) command: Modifier,
}

impl InputContext {
    /// The input of `profile`: its behaviour, its person's habits, a trackpad for laptops and macOS, a mouse wheel otherwise.
    pub(crate) fn of(profile: &Profile, resolved: &Resolved) -> InputContext {
        let laptop = matches!(profile.device.battery, Battery::Present(_));
        let mac = profile.device.os.name == OsName::Macos;
        InputContext {
            preset: Preset::of_profile(profile.behavior.input, &profile.noise.seed),
            scroll: if laptop || mac {
                ScrollDevice::Trackpad
            } else {
                ScrollDevice::WheelMouse
            },
            width: match (&profile.device.window, profile.device.screens.first()) {
                (Some(window), _) => window.width,
                (None, Some(screen)) => screen.avail_width,
                (None, None) => 0,
            },
            layout: keyboard_of(profile, resolved).0,
            command: if mac {
                Modifier::Meta
            } else {
                Modifier::Control
            },
        }
    }
}

impl Pointers {
    /// A schedule starting where the profile's pointer is, with the profile's next draw stream.
    pub(crate) fn begin(&self, id: &ProfileId, input: &InputContext) -> Schedule {
        let mut states = self
            .states
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let state = states
            .entry(*id)
            .or_insert_with(|| PointerState::begin(input.width));
        let noise = Noise::for_schedule(&state.draws, state.schedules);
        state.schedules += 1;
        let rest = state
            .moved
            .map_or(f64::INFINITY, |at| at.elapsed().as_secs_f64() * 1000.0);
        Schedule::new(input.preset, noise, state.at)
            .on_layout(&input.layout)
            .after_rest(rest)
    }

    /// Records where the pointer ended, still for `rest_ms` by now.
    pub(crate) fn end(&self, id: &ProfileId, at: Point, rest_ms: f64) {
        let mut states = self
            .states
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let state = states.entry(*id).or_insert_with(|| PointerState::begin(0));
        state.at = at;
        let rest = Duration::try_from_secs_f64(rest_ms / 1000.0).ok();
        state.moved = rest.and_then(|rest| Instant::now().checked_sub(rest));
    }

    /// Forgets a profile that stopped.
    pub(crate) fn forget(&self, id: &ProfileId) {
        let mut states = self
            .states
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        states.remove(id);
    }
}
