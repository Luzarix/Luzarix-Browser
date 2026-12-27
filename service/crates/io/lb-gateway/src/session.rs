//! One engine connection: SOCKS5 with the route token as user name, then CONNECT, UDP ASSOCIATE or RESOLVE through the
//! route's way. Unknown tokens, blocked routes and failing upstreams get a refusal; there is no other way out.

use std::io::{self, ErrorKind};
use std::net::{IpAddr, Ipv4Addr};
use std::sync::Arc;

use lb_socks::address::is_localhost;
use lb_socks::socks5::{
    AuthStatus, Command, Greeting, Method, MethodSelection, Reply, ReplyCode, Request, UserPass,
};
use lb_socks::{Address, Destination};
use lb_upstream::wire::read_message;
use lb_upstream::{UpstreamError, UpstreamResult};
use tokio::io::{AsyncWriteExt, copy_bidirectional_with_sizes};
use tokio::net::TcpStream;
use tokio::sync::OwnedSemaphorePermit;

use crate::accounting::Counted;
use crate::associate::associate;
use crate::codes::reply_code;
use crate::exit_move::{Pulse, left_behind};
use crate::names::home::is_of_home;
use crate::open::open;
use crate::route::{Route, Routes, Way};
use crate::{Limits, Shared};

/// Serves one connection; `_permit` holds its place among the gateway's sessions.
pub(crate) async fn serve(
    mut engine: TcpStream,
    shared: Arc<Shared>,
    _permit: OwnedSemaphorePermit,
) {
    let _ = engine.set_nodelay(true);
    let limit = shared.limits.handshake;
    let admitted = tokio::time::timeout(limit, admit(&mut engine, &shared.routes)).await;
    let Ok(Ok((route, request))) = admitted else {
        return;
    };
    match request.command {
        Command::Connect => connect(engine, &route, &request.destination, &shared.limits).await,
        Command::UdpAssociate => {
            let ended = associate(engine, &route, &request.destination, &shared.limits).await;
            tracing::debug!(route = %route.label, "UDP association ended: {ended:?}");
        }
        Command::Resolve => resolve(engine, &route, &request.destination).await,
        // BIND is not used by the engine.
        Command::Bind => {
            let _ = reply(&mut engine, ReplyCode::CommandNotSupported, nowhere()).await;
        }
    }
}

/// Greeting, login with the token and the request.
async fn admit(engine: &mut TcpStream, routes: &Routes) -> UpstreamResult<(Arc<Route>, Request)> {
    let greeting = read_message(engine, Greeting::parse).await?;
    let mut bytes = Vec::with_capacity(8);
    if !greeting.methods.contains(&Method::UserPass) {
        MethodSelection {
            method: Method::NoAcceptable,
        }
        .write(&mut bytes);
        engine.write_all(&bytes).await?;
        return Err(UpstreamError::Auth("no token offered".into()));
    }
    MethodSelection {
        method: Method::UserPass,
    }
    .write(&mut bytes);
    engine.write_all(&bytes).await?;
    let login = read_message(engine, UserPass::parse).await?;
    let route = std::str::from_utf8(&login.username)
        .ok()
        .and_then(|token| routes.get(token));
    bytes.clear();
    AuthStatus {
        success: route.is_some(),
    }
    .write(&mut bytes);
    engine.write_all(&bytes).await?;
    let route = route.ok_or_else(|| UpstreamError::Auth("unknown token".into()))?;
    let request = read_message(engine, Request::parse).await?;
    Ok((route, request))
}

/// `0.0.0.0:0`, the bound address of replies that bind nothing.
pub(crate) fn nowhere() -> Destination {
    Destination {
        address: Address::V4(Ipv4Addr::UNSPECIFIED),
        port: 0,
    }
}

/// Writes a reply with `bound`.
pub(crate) async fn reply(
    engine: &mut TcpStream,
    code: ReplyCode,
    bound: Destination,
) -> UpstreamResult<()> {
    let mut bytes = Vec::with_capacity(32);
    Reply { code, bound }
        .write(&mut bytes)
        .map_err(|e| UpstreamError::Protocol(e.to_string()))?;
    engine.write_all(&bytes).await?;
    Ok(())
}

/// Tor's RESOLVE: the name resolved by the route's way out, the first address answered as the bound address. The names
/// of this computer are answered here, as Chrome does.
async fn resolve(mut engine: TcpStream, route: &Route, target: &Destination) {
    let Address::Domain(host) = &target.address else {
        let _ = reply(&mut engine, ReplyCode::Succeeded, target.clone()).await;
        return;
    };
    let resolved = match route.way() {
        Way::Upstream(_) if is_localhost(host) => Ok(vec![IpAddr::V4(Ipv4Addr::LOCALHOST)]),
        Way::Upstream(_) if is_of_home(host) => route.names.addresses(route, host).await,
        Way::Upstream(upstream) => match upstream.resolve(host).await {
            Err(UpstreamError::ResolveUnsupported) => route.names.addresses(route, host).await,
            resolved => resolved,
        },
        Way::Blocked(why) => Err(UpstreamError::Refused(why)),
    };
    let answer = resolved.map(|addresses| addresses.into_iter().next());
    match answer {
        Ok(Some(address)) => {
            let bound = Destination {
                address: match address {
                    IpAddr::V4(v4) => Address::V4(v4),
                    IpAddr::V6(v6) => Address::V6(v6),
                },
                port: 0,
            };
            let _ = reply(&mut engine, ReplyCode::Succeeded, bound).await;
        }
        Ok(None) => {
            let _ = reply(&mut engine, ReplyCode::HostUnreachable, nowhere()).await;
        }
        Err(e) => {
            tracing::debug!(route = %route.label, "resolve {host}: {e}");
            let _ = reply(&mut engine, reply_code(&e), nowhere()).await;
        }
    }
}

/// Whether both sides came to an end of their own. HTTPS proxies often leave without the goodbye of TLS.
fn in_order(copied: &io::Result<(u64, u64)>) -> bool {
    copied
        .as_ref()
        .err()
        .is_none_or(|broke| broke.kind() == ErrorKind::UnexpectedEof)
}

async fn connect(mut engine: TcpStream, route: &Route, target: &Destination, limits: &Limits) {
    let (mut cut, mut moves) = (route.switch.watch(), route.moves.watch());
    let upstream = match route.way() {
        Way::Upstream(upstream) => upstream,
        Way::Blocked(why) => {
            tracing::debug!(route = %route.label, "blocked: {why}");
            route.traffic.refuse();
            let _ = reply(&mut engine, ReplyCode::NotAllowed, nowhere()).await;
            return;
        }
    };
    let opened = tokio::select! {
        opened = open(upstream.as_ref(), target) => opened,
        () = cut.cut() => Err(UpstreamError::Refused("the route changed".into())),
    };
    let mut tunnel = match opened {
        Ok(tunnel) => tunnel,
        Err(e) => {
            tracing::debug!(route = %route.label, "upstream: {e}");
            route.traffic.refuse();
            let _ = reply(&mut engine, reply_code(&e), nowhere()).await;
            return;
        }
    };
    if reply(&mut engine, ReplyCode::Succeeded, nowhere())
        .await
        .is_err()
    {
        return;
    }
    let _open = route.traffic.open();
    let pulse = Pulse::default();
    let size = limits.buffer;
    let mut counted = Counted::new(&mut engine, &route.traffic, &pulse);
    let closed = tokio::select! {
        copied = copy_bidirectional_with_sizes(&mut counted, &mut tunnel, size, size) => in_order(&copied),
        () = cut.cut() => false,
        () = left_behind(&mut moves, &pulse) => false,
    };
    if !closed {
        // It broke: closed in order, half an answer would pass for a whole one.
        let _ = engine.set_zero_linger();
    }
}
