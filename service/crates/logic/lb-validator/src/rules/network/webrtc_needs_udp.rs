//! `network.webrtc_needs_udp` (warning): WebRTC over UDP through the proxy needs a proxy that carries UDP. Tor has a rule
//! of its own.

use crate::context::{Context, describe, finding};
use crate::rules::Check;
use lb_profile_schema::network::WebRtcMode;
use lb_profile_schema::validation::{Finding, Level, Rule};

/// The rule.
#[derive(Debug)]
pub struct This;

impl Check for This {
    fn rule(&self) -> Rule {
        describe(
            "network.webrtc_needs_udp",
            Level::Warning,
            &["network.webrtc", "state.resolved.exit.udp"],
        )
    }

    fn check(&self, context: &Context<'_>) -> Vec<Finding> {
        let Some(exit) = context.state.and_then(|s| s.resolved.exit.as_ref()) else {
            return Vec::new();
        };
        let network = &context.profile.network;
        let through_tor = network.route.tor().is_some();
        if network.webrtc == WebRtcMode::ProxyUdp && !exit.udp && !through_tor {
            return vec![finding(&self.rule(), "network.webrtc", &[])];
        }
        Vec::new()
    }
}
