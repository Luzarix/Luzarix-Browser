//! The exit of a running profile's proxy, watched while the profile is used. Proxies whose exits are home connections go
//! on from another address when a device leaves, some every few minutes; what is open stays on the old address, what
//! opens now leaves from the new one, and a site sees one visit from two. At home that cannot be. So a move is noticed
//! within seconds and the open sessions are taken along ([`lb_gateway::Routes::exit_moved`]).
//!
//! The question is one datagram to a STUN server through a new association (one service that tells the address, and less
//! often, when the proxy carries no UDP), and only while the profile uses its network. A move is believed when the full
//! check of the proxy finds it too; that check also keeps the proxy's list entry right and warns when the profile's
//! clock and languages belong to another country now.

use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use lb_gateway::{Token, Way};
use lb_geo::{Look, look};
use lb_profile_schema::ProfileId;
use lb_profile_schema::network::ProxyId;
use lb_udp_relay::{UdpSupport, has_udp, stun_servers};
use lb_upstream::Upstream;
use tokio::time::Instant;

use super::exit_values;
use super::geo::{OFFLINE, ip_services};
use crate::proxy_checks::check_listed;
use crate::service::Service;

/// How often the profile's traffic is looked at.
const TICK: Duration = Duration::from_secs(1);

/// Time between two questions for the exit: by a datagram, and by a service over HTTPS, which costs ten times as much.
const BY_DATAGRAM: Duration = Duration::from_secs(5);
const BY_SERVICE: Duration = Duration::from_secs(20);

/// How long an answer may take.
const LIMIT: Duration = Duration::from_secs(4);

/// So many addresses in turn that no second look found again: the proxy gives every connection its own.
const RESTLESS: u8 = 3;

/// The exit as the looks see it.
#[derive(Debug)]
struct Exit {
    ips: Vec<IpAddr>,
    /// A look found it again since it became the exit.
    steady: bool,
    /// Exits in turn that no look found again.
    restless: u8,
}

/// What a move of the exit asks for.
#[derive(Debug, PartialEq, Eq)]
enum Move {
    /// The sessions go along.
    Follow,
    /// The exit left before a second look at it: nothing to go along with yet.
    Wait,
    /// Every connection has an exit of its own: there is no move to follow.
    GiveUp,
}

impl Exit {
    /// The exit the start of the profile measured.
    fn measured(ips: Vec<IpAddr>) -> Exit {
        Exit {
            ips,
            steady: true,
            restless: 0,
        }
    }

    fn found_again(&mut self) {
        self.steady = true;
        self.restless = 0;
    }

    fn moved_to(&mut self, ips: Vec<IpAddr>) -> Move {
        self.ips = ips;
        if std::mem::replace(&mut self.steady, false) {
            return Move::Follow;
        }
        self.restless += 1;
        if self.restless < RESTLESS {
            Move::Wait
        } else {
            Move::GiveUp
        }
    }
}

/// Watches the exit of the profile's proxy until the route `token` ends. Without a proxy there is nothing to watch: the
/// computer's own connection takes everything along by itself.
pub(crate) fn start(service: &Arc<Service>, id: &ProfileId, token: Token) {
    if std::env::var_os(OFFLINE).is_some() {
        return;
    }
    let Ok((profile, state)) = service.profiles.get(id) else {
        return;
    };
    let (Some(proxy), Some(exit)) = (profile.network.proxy, state.resolved.exit) else {
        return;
    };
    let watch = Watch {
        service: service.clone(),
        id: *id,
        token,
        proxy,
        asked: 0,
    };
    tokio::spawn(watch.run(Exit::measured(exit.ips)));
}

struct Watch {
    service: Arc<Service>,
    id: ProfileId,
    token: Token,
    proxy: ProxyId,
    /// Questions asked: the services take turns.
    asked: usize,
}

impl Watch {
    async fn run(mut self, mut exit: Exit) {
        let (mut carried, mut last) = (0, Instant::now());
        loop {
            tokio::time::sleep(TICK).await;
            let Some(route) = self.service.gateway.routes().get(self.token.as_str()) else {
                return;
            };
            let Way::Upstream(upstream) = route.way() else {
                return;
            };
            let traffic = route.traffic.snapshot();
            drop(route);
            let now = traffic.sent + traffic.received;
            let every = if upstream.carries_udp() {
                BY_DATAGRAM
            } else {
                BY_SERVICE
            };
            if now == carried || last.elapsed() < every {
                continue;
            }
            (carried, last) = (now, Instant::now());
            match self.left(&upstream, &exit.ips).await {
                Some(false) => exit.found_again(),
                Some(true) if !self.follow(&mut exit).await => return,
                _ => {}
            }
        }
    }

    /// Whether the proxy leaves from another address than `ips` now; `None` without an answer.
    async fn left(&mut self, upstream: &Arc<dyn Upstream>, ips: &[IpAddr]) -> Option<bool> {
        if upstream.carries_udp() {
            return match has_udp(upstream.as_ref(), &stun_servers(), ips, LIMIT).await {
                UdpSupport::Works => Some(false),
                UdpSupport::Elsewhere(_) => Some(true),
                UdpSupport::Unsupported(_) | UdpSupport::Silent => None,
            };
        }
        let services = ip_services(&self.service.settings());
        let service = services.get(self.asked % services.len().max(1))?.clone();
        self.asked += 1;
        match look(upstream.clone(), &[service], ips, LIMIT).await {
            Ok(Look::Same) => Some(false),
            Ok(Look::Other) => Some(true),
            Ok(Look::Silent) | Err(_) => None,
        }
    }

    /// Goes along with the exit when the proxy's check finds the move too; `false` when there is no exit to follow.
    async fn follow(&self, exit: &mut Exit) -> bool {
        let Ok(check) = check_listed(&self.service, &self.proxy, None).await else {
            return true;
        };
        let Some(found) = check.exit.filter(|_| check.ok) else {
            return true;
        };
        if found.ips.iter().any(|ip| exit.ips.contains(ip)) {
            return true;
        }
        let step = exit.moved_to(found.ips.clone());
        tracing::info!(profile = %self.id.0, "the proxy's exit has another address: {step:?}");
        if step == Move::Follow {
            self.service.gateway.routes().exit_moved(&self.token);
        }
        exit_values::keep_exit(&self.service, &self.id, &found);
        step != Move::GiveUp
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(last: u8) -> Vec<IpAddr> {
        vec![IpAddr::from([192, 0, 2, last])]
    }

    #[test]
    fn a_steady_exit_that_moves_is_followed_each_time() {
        let mut exit = Exit::measured(at(1));
        assert_eq!(exit.moved_to(at(2)), Move::Follow);
        exit.found_again();
        assert_eq!(exit.moved_to(at(3)), Move::Follow);
        assert_eq!(exit.ips, at(3));
    }

    #[test]
    fn an_exit_that_no_look_finds_again_is_not_followed_and_soon_not_asked_for() {
        let mut exit = Exit::measured(at(1));
        assert_eq!(exit.moved_to(at(2)), Move::Follow);
        assert_eq!(exit.moved_to(at(3)), Move::Wait);
        assert_eq!(exit.moved_to(at(4)), Move::Wait);
        assert_eq!(exit.moved_to(at(5)), Move::GiveUp);
    }

    #[test]
    fn one_quick_change_does_not_end_the_watch() {
        let mut exit = Exit::measured(at(1));
        exit.moved_to(at(2));
        exit.moved_to(at(3));
        exit.found_again();
        assert_eq!(exit.moved_to(at(4)), Move::Follow);
        assert_eq!(exit.moved_to(at(5)), Move::Wait);
    }
}
