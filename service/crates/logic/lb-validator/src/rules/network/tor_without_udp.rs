//! `network.tor_without_udp` (warning): WebRTC over UDP is chosen for a profile that goes through Tor, which carries
//! none.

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
            "network.tor_without_udp",
            Level::Warning,
            &["network.tor", "network.webrtc"],
        )
    }

    fn check(&self, context: &Context<'_>) -> Vec<Finding> {
        let network = &context.profile.network;
        if network.route.tor().is_some() && network.webrtc == WebRtcMode::ProxyUdp {
            return vec![finding(&self.rule(), "network.webrtc", &[])];
        }
        Vec::new()
    }
}
