//! UDP ASSOCIATE of the engine: a relay socket for the engine and an association of the route's upstream, pumped
//! until the engine ends it or the route changes. When a proxy ends one that worked, the next takes its place: the
//! engine's peers see another port of the exit, as behind a router that forgot the old one, and QUIC and WebRTC go on.
//! Without a next one the engine's ends too, so it does not send into nothing. An upstream that carries no UDP is
//! refused and counted, so the service can report it and the engine falls back as Chrome does without UDP (QUIC off,
//! WebRTC over TCP).

use std::io;
use std::sync::Arc;
use std::time::Duration;

use lb_socks::Destination;
use lb_socks::socks5::ReplyCode;
use lb_udp_relay::{EngineSide, Lifetime, pump};
use lb_upstream::{UdpAssociation, Upstream, UpstreamError};
use tokio::net::TcpStream;

use crate::Limits;
use crate::accounting::Traffic;
use crate::codes::reply_code;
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
    let mut cut = route.switch.watch();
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
    let (traffic, idle) = (&route.traffic, limits.udp_idle);
    tokio::select! {
        ended = relay(&mut engine, &mut side, association, &*upstream, traffic, idle) => Some(ended),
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

/// The relay socket for the engine; datagrams to this computer stay out of a proxy.
async fn engine_side(declared: &Destination, upstream: &dyn Upstream) -> io::Result<EngineSide> {
    let side = EngineSide::bind(declared).await?;
    Ok(if upstream.reaches_this_computer() {
        side
    } else {
        side.without_this_computer()
    })
}

/// Relays through `association` and through the next ones when the proxy ends one that worked.
async fn relay(
    engine: &mut TcpStream,
    side: &mut EngineSide,
    mut association: UdpAssociation,
    upstream: &dyn Upstream,
    traffic: &Traffic,
    idle: Duration,
) -> Lifetime {
    loop {
        let ended = pump(engine, side, &association, traffic, idle).await;
        if ended != (Lifetime::UpstreamClosed { answered: true }) {
            return ended;
        }
        match upstream.associate().await {
            Ok(next) => association = next,
            Err(_) => return ended,
        }
    }
}
