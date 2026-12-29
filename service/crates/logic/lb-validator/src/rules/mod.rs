//! The rules: one file per rule in `rules/<area>/`; [`all`] lists every one.

pub mod catalog;
pub mod cpu;
pub mod device;
pub mod fonts;
pub mod gpu;
pub mod hardware;
pub mod locale;
pub mod memory;
pub mod network;
pub mod os;
pub mod screen;
pub mod voices;
pub mod window;

use lb_profile_schema::validation::{Finding, Rule};

use crate::context::Context;

/// A rule: its description and its check.
pub trait Check: Sync + std::fmt::Debug {
    /// The description (id, level, message key, fields read).
    fn rule(&self) -> Rule;
    /// The findings for a profile.
    fn check(&self, context: &Context<'_>) -> Vec<Finding>;
}

/// Every rule.
pub fn all() -> &'static [&'static dyn Check] {
    &[
        &catalog::references_exist::This,
        &cpu::apple_core_counts::This,
        &device::battery_matches_screen::This,
        &device::one_of_a_kind::This,
        &fonts::set_matches_os::This,
        &gpu::angle_backend_matches_os::This,
        &gpu::drawn_by_a_card::This,
        &gpu::draws_like_host::This,
        &gpu::driver_filtering_matches_gpu::This,
        &gpu::set_matches_os::This,
        &gpu::sold_together::This,
        &hardware::gpu_memory_within_host::This,
        &hardware::memory_within_host::This,
        &hardware::within_host::This,
        &locale::matches_exit_country::This,
        &memory::enough_for_os::This,
        &memory::plausible_for_cores::This,
        &network::one_computer_an_address::This,
        &network::tor_is_recognised::This,
        &network::tor_without_udp::This,
        &network::webrtc_needs_udp::This,
        &os::build_matches_version::This,
        &os::foreign_os::This,
        &screen::color_depth_fits_hdr::This,
        &screen::dpr_typical_for_os::This,
        &screen::size_of_a_monitor::This,
        &voices::set_matches_os::This,
        &window::fits_screen::This,
    ]
}
