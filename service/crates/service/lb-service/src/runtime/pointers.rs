//! Natural input of running profiles: where each profile's pointer is, how many schedules it has played, and the
//! schedule of an action (`lb-humanize`) from the profile's seed and behaviour — so the engine plays timed events
//! itself and a click always follows a move to its point.

use std::collections::HashMap;
use std::sync::Mutex;

use lb_api::common::input::Modifier;
use lb_humanize::noise::Noise;
use lb_humanize::{Point, Preset, Schedule, ScrollDevice};
use lb_profile_schema::Profile;
use lb_profile_schema::ProfileId;
use lb_profile_schema::device::battery::Battery;
use lb_profile_schema::device::os::OsName;
use lb_profile_schema::resolved::Resolved;

use super::model::keyboard_of;

/// The pointer of one profile.
#[derive(Debug, Clone, Copy, Default)]
struct PointerState {
    at: Point,
    schedules: u64,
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
    pub(crate) seed: lb_profile_schema::Seed,
    pub(crate) layout: String,
    /// The modifier of shortcuts (copy, select all).
    pub(crate) command: Modifier,
}

impl InputContext {
    /// The input of `profile`: its behaviour, its seed, a trackpad for laptops and macOS, a mouse wheel otherwise.
    pub(crate) fn of(profile: &Profile, resolved: &Resolved) -> InputContext {
        let laptop = matches!(profile.device.battery, Battery::Present(_));
        let mac = profile.device.os.name == OsName::Macos;
        InputContext {
            preset: Preset::for_mode(profile.behavior.input),
            scroll: if laptop || mac {
                ScrollDevice::Trackpad
            } else {
                ScrollDevice::WheelMouse
            },
            seed: profile.noise.seed.clone(),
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
        let state = states.entry(*id).or_default();
        let noise = Noise::for_schedule(&input.seed, state.schedules);
        state.schedules += 1;
        Schedule::new(input.preset, noise, state.at).on_layout(&input.layout)
    }

    /// Records where the pointer ended.
    pub(crate) fn end(&self, id: &ProfileId, at: Point) {
        let mut states = self
            .states
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        states.entry(*id).or_default().at = at;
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
