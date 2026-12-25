//! The system of the device a route leaves by, told by a service that shows a caller its own TCP handshake. The order
//! of the options names the family; Windows and Apple share one order when timestamps are on, there the TTL decides
//! (Windows starts at 128, the others at 64).

use std::sync::Arc;
use std::time::Duration;

use lb_profile_schema::exit_system::ExitSystem;
use lb_upstream::Upstream;
use serde::Deserialize;

use crate::asking;

/// The service asked: its JSON has the caller's SYN in `tcpip.tcp_syn`.
pub const SYSTEM_SERVICE: &str = "https://tls.peet.ws/api/all";

#[derive(Debug, Deserialize)]
struct Answer {
    tcpip: Handshake,
}

#[derive(Debug, Deserialize)]
struct Handshake {
    tcp_syn: Syn,
}

#[derive(Debug, Deserialize)]
struct Syn {
    ttl: u8,
    options: Vec<String>,
}

/// Asks `service` through `upstream`; `None` when it does not answer within `limit` or the handshake is of no known
/// family.
pub async fn exit_system(
    upstream: Arc<dyn Upstream>,
    service: &str,
    extra_roots: &[Vec<u8>],
    limit: Duration,
) -> Option<ExitSystem> {
    let tls = lb_upstream::tls::connector(extra_roots).ok()?;
    let asked = asking::get(upstream.as_ref(), &tls, service);
    let text = tokio::time::timeout(limit, asked).await.ok().flatten()?;
    let answer: Answer = serde_json::from_str(&text).ok()?;
    family(&answer.tcpip.tcp_syn)
}

fn family(syn: &Syn) -> Option<ExitSystem> {
    let options: Vec<&str> = syn.options.iter().map(String::as_str).collect();
    match options.as_slice() {
        ["mss", "sackOK", ..] => Some(ExitSystem::Linux),
        ["mss", "nop", "wscale", ..] if syn.ttl > 64 => Some(ExitSystem::Windows),
        ["mss", "nop", "wscale", ..] => Some(ExitSystem::Apple),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn syn(ttl: u8, options: &str) -> Syn {
        Syn {
            ttl,
            options: options.split(',').map(String::from).collect(),
        }
    }

    #[test]
    fn the_handshakes_of_the_families_are_told_apart() {
        let known = [
            (113, "mss,nop,wscale,nop,nop,sackOK", ExitSystem::Windows),
            (
                120,
                "mss,nop,wscale,nop,nop,timestamp,sackOK",
                ExitSystem::Windows,
            ),
            (51, "mss,sackOK,timestamp,nop,wscale", ExitSystem::Linux),
            (
                52,
                "mss,nop,wscale,nop,nop,timestamp,sackOK,eol",
                ExitSystem::Apple,
            ),
        ];
        for (ttl, options, family_of) in known {
            assert_eq!(
                family(&syn(ttl, options)),
                Some(family_of),
                "{ttl} {options}"
            );
        }
        assert_eq!(family(&syn(64, "mss")), None);
    }
}
