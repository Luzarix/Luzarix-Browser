//! UDP ASSOCIATE of the engine: a relay socket for the engine and an association of the route's upstream, pumped
//! until either side ends it or the route changes. An upstream that carries no UDP is refused and counted, so the
//! service can report it and the engine falls back as Chrome does without UDP (QUIC off, WebRTC over TCP).

use lb_socks::Destination;
use lb_socks::socks5::ReplyCode;
use lb_udp_relay::{EngineSide, Lifetime, pump};
use lb_upstream::UpstreamError;
use tokio::net::TcpStream;

use crate::Limits;
use crate::codes::reply_code;
use crate::route::{Route, Way};
use crate::session::{nowhere, reply};

/// Serves one UDP ASSOCIATE request whose engine declared `declared` as its source.
pub(crate) async fn associate(
    mut engine: TcpStream,
    route: &Route,
    declared: &Destination,
    limits: &Limits,
) -> Option<Lifetime> {
    let mut cut = route.switch.watch();
    let upstream = match route.way() {
        Way::Upstream(upstream) if upstream.carries_udp() => upstream,
        Way::Upstream(_) => {
            refuse(&mut engine, route, ReplyCode::CommandNotSupported, "no UDP").await;
            return None;
        }
        Way::Blocked(why) => {
            refuse(&mut engine, route, ReplyCode::NotAllowed, &why).await;
            return None;
        }
    };
    let opened = tokio::select! {
        opened = upstream.associate() => opened,
        () = cut.cut() => Err(UpstreamError::Refused("the route changed".into())),
    };
    let association = match opened {
        Ok(association) => association,
        Err(e) => {
            refuse(&mut engine, route, reply_code(&e), &e.to_string()).await;
            return None;
        }
    };
    let side = match EngineSide::bind(declared).await {
        Ok(side) if upstream.reaches_this_computer() => side,
        Ok(side) => side.without_this_computer(),
        Err(e) => {
            refuse(
                &mut engine,
                route,
                ReplyCode::GeneralFailure,
                &e.to_string(),
            )
            .await;
            return None;
        }
    };
    let bound = side
        .address()
        .map(Destination::from)
        .unwrap_or_else(|_| nowhere());
    reply(&mut engine, ReplyCode::Succeeded, bound).await.ok()?;
    let _open = route.traffic.open();
    tokio::select! {
        ended = pump(&mut engine, side, association, &route.traffic, limits.udp_idle) => Some(ended),
        () = cut.cut() => None,
    }
}

async fn refuse(engine: &mut TcpStream, route: &Route, code: ReplyCode, why: &str) {
    tracing::debug!(route = %route.label, "UDP refused: {why}");
    route.traffic.refuse_udp();
    let _ = reply(engine, code, nowhere()).await;
}
