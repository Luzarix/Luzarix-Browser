//! UDP ASSOCIATE of the engine: a relay socket for the engine and an association of the route's upstream, pumped
//! until the engine ends it or the route changes. When a proxy ends one that worked, the next takes its place: the
//! engine's peers see another port of the exit, as behind a router that forgot the old one, and QUIC and WebRTC go on. So
//! does WebRTC when the proxy goes on from another exit address; QUIC ends in its next pause ([`crate::exit_move`]).
//! Without a next one the engine's ends too, so it does not send into nothing. An upstream that carries no UDP is
//! refused and counted: to the engine a network that blocks UDP, where QUIC fails and WebRTC finds no address outside.

use std::io;
use std::sync::Arc;
use std::time::Duration;

use lb_socks::Destination;
use lb_socks::socks5::ReplyCode;
use lb_udp_relay::{EngineSide, Lifetime, pump};
use lb_upstream::{UdpAssociation, Upstream, UpstreamError};
use tokio::net::TcpStream;

use crate::Limits;
use crate::codes::reply_code;
use crate::exit_move::{Beating, Pulse, paused};
use crate::kill_switch::Cut;
use crate::route::{Route, Way};
use crate::session::{nowhere, reply};

/// Serves one UDP ASSOCIATE request whose engine declared `declared` as its source.
pub(crate) async fn associate(
    mut engine: TcpStream,
    route: &Route,
    declared: &Destination,
    limits: &Limits,
) -> Option<Lifetime> {
    let (mut cut, mut moves) = (route.switch.watch(), route.moves.watch());
    let (upstream, association, mut side) = match open(route, declared, &mut cut).await {
        Ok(opened) => opened,
        Err((code, why)) => {
            tracing::debug!(route = %route.label, "UDP refused: {why}");
            route.traffic.refuse_udp();
            let _ = reply(&mut engine, code, nowhere()).await;
            return None;
        }
    };
    let bound = side
        .address()
        .map(Destination::from)
        .unwrap_or_else(|_| nowhere());
    reply(&mut engine, ReplyCode::Succeeded, bound).await.ok()?;
    let _open = route.traffic.open();
    let pulse = Pulse::default();
    let mut relay = Relay {
        engine: &mut engine,
        side: &mut side,
        association,
        upstream: &*upstream,
        meter: Beating {
            traffic: &route.traffic,
            pulse: &pulse,
        },
        idle: limits.udp_idle,
    };
    tokio::select! {
        ended = relay.run(&mut moves) => ended,
        () = cut.cut() => None,
    }
}

/// The route's way out, its association and the relay socket for the engine; or the reply that refuses and why.
async fn open(
    route: &Route,
    declared: &Destination,
    cut: &mut Cut,
) -> Result<(Arc<dyn Upstream>, UdpAssociation, EngineSide), (ReplyCode, String)> {
    let upstream = match route.way() {
        Way::Upstream(upstream) if upstream.carries_udp() => upstream,
        Way::Upstream(_) => return Err((ReplyCode::CommandNotSupported, "no UDP".into())),
        Way::Blocked(why) => return Err((ReplyCode::NotAllowed, why)),
    };
    let opened = tokio::select! {
        opened = upstream.associate() => opened,
        () = cut.cut() => Err(UpstreamError::Refused("the route changed".into())),
    };
    let association = opened.map_err(|e| (reply_code(&e), e.to_string()))?;
    let side = engine_side(declared, &*upstream)
        .await
        .map_err(|e| (ReplyCode::GeneralFailure, e.to_string()))?;
    Ok((upstream, association, side))
}

/// The relay socket for the engine; datagrams to this computer stay out of a proxy, and those to IPv6 addresses out of
/// one that opens no connections to such.
async fn engine_side(declared: &Destination, upstream: &dyn Upstream) -> io::Result<EngineSide> {
    let side = EngineSide::bind(declared).await?;
    if upstream.reaches_this_computer() {
        return Ok(side);
    }
    let side = side.without_this_computer();
    Ok(if upstream.carries_ipv6() {
        side
    } else {
        side.without_ipv6()
    })
}

/// What an engine's association needs to go on through one of the proxy's after another.
struct Relay<'a> {
    engine: &'a mut TcpStream,
    side: &'a mut EngineSide,
    association: UdpAssociation,
    upstream: &'a dyn Upstream,
    meter: Beating<'a>,
    idle: Duration,
}

impl Relay<'_> {
    /// Relays through the association, and through the next one when the proxy ends one that worked or its exit has
    /// moved. A proxy that gives no next one after a move keeps the one that still works. `None` when a QUIC connection
    /// was left behind by the exit.
    async fn run(&mut self, moves: &mut Cut) -> Option<Lifetime> {
        loop {
            let ended = tokio::select! {
                ended = self.pump() => Some(ended),
                () = moves.cut() => None,
            };
            if ended.is_none() && self.side.carries_quic() {
                let pulse = self.meter.pulse;
                return tokio::select! {
                    ended = self.pump() => Some(ended),
                    () = paused(pulse) => None,
                };
            }
            if let Some(ended) = ended
                && ended != (Lifetime::UpstreamClosed { answered: true })
            {
                return Some(ended);
            }
            match (self.upstream.associate().await, ended) {
                (Ok(next), _) => self.association = next,
                (Err(_), Some(ended)) => return Some(ended),
                (Err(_), None) => {}
            }
        }
    }

    async fn pump(&mut self) -> Lifetime {
        let (meter, idle) = (&self.meter, self.idle);
        pump(self.engine, self.side, &self.association, meter, idle).await
    }
}
