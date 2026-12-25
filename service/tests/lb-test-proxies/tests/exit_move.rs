//! A proxy that goes on from another exit address takes the route's open sessions along, as a home router does: what is
//! being loaded comes to its end first, a quiet connection ends, one of QUIC too, and WebRTC's association goes on through
//! the proxy's next one.

mod common;

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use common::{address, by_name, options, settings, table};
use lb_api::methods::proxies::info::ProxyProtocol;
use lb_gateway::{Gateway, Limits, Listener, Token, Way};
use lb_socks::Destination;
use lb_test_proxies::FAR;
use lb_test_proxies::echo::{tcp_echo, udp_echo};
use lb_test_proxies::socks5::socks5_proxy;
use lb_upstream::proxy_url::ProxyAddress;
use lb_upstream::{Tunnel, UdpAssociation, Upstream, for_proxy};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::time::timeout;

/// A profile's route through a SOCKS5 proxy with UDP, and the engine's side of it.
async fn route() -> (Gateway, Listener, Token, Arc<dyn Upstream>) {
    let proxy = socks5_proxy(options(None, true)).await;
    let way = for_proxy(
        &address(ProxyProtocol::Socks5, &proxy, None),
        &settings(table()),
    );
    // The proxy lives as long as the test.
    std::mem::forget(proxy);
    let gateway = Gateway::new(Limits::default());
    let token = gateway
        .routes()
        .add("profile", Way::Upstream(way.expect("proxy")));
    let listener = gateway.listen().await.expect("listener");
    let engine = ProxyAddress {
        protocol: ProxyProtocol::Socks5,
        host: "127.0.0.1".into(),
        port: listener.address().port(),
        username: Some(token.as_str().to_string()),
        password: Some(String::new()),
    };
    let engine = for_proxy(&engine, &settings(table())).expect("engine side");
    (gateway, listener, token, engine)
}

/// One message there and back; `false` when the connection has ended.
async fn carries(tunnel: &mut Tunnel) -> bool {
    let mut back = [0u8; 4];
    tunnel.write_all(b"ping").await.is_ok() && tunnel.read_exact(&mut back).await.is_ok()
}

#[tokio::test]
async fn a_connection_ends_when_it_pauses_after_the_move() {
    let echo = tcp_echo().await;
    let (gateway, _listener, token, engine) = route().await;
    let mut busy = engine.connect(&by_name(echo.address)).await.expect("busy");
    let mut quiet = engine.connect(&by_name(echo.address)).await.expect("quiet");
    assert!(carries(&mut quiet).await);
    tokio::time::sleep(Duration::from_millis(2200)).await;
    assert!(carries(&mut busy).await);
    assert!(gateway.routes().exit_moved(&token));
    let mut rest = [0u8; 1];
    let ended = timeout(Duration::from_secs(1), quiet.read(&mut rest)).await;
    assert!(matches!(ended, Ok(Ok(0) | Err(_))), "quiet: {ended:?}");
    let mut later = engine.connect(&by_name(echo.address)).await.expect("later");
    for _ in 0..7 {
        assert!(carries(&mut busy).await, "it ended while it was loading");
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    let ended = timeout(Duration::from_secs(3), busy.read(&mut rest)).await;
    assert!(matches!(ended, Ok(Ok(0) | Err(_))), "paused: {ended:?}");
    assert!(carries(&mut later).await, "it left from the new address");
}

/// The first bytes of a STUN request, with which WebRTC begins, and of a QUIC connection.
const WEBRTC: &[u8] = &[0x00, 0x01, 0x00, 0x00];
const QUIC: &[u8] = &[0xC3, 0x00, 0x00, 0x00, 0x01];

/// Sends until the echo comes back: a datagram may be lost, as anywhere.
async fn heard(association: &UdpAssociation, target: &Destination, message: &[u8]) -> bool {
    let mut buffer = vec![0u8; 64];
    for _ in 0..20 {
        let sent = association.send(target, message, &mut Vec::new()).await;
        sent.expect("the engine's relay takes datagrams");
        let answer = timeout(Duration::from_millis(250), association.recv(&mut buffer)).await;
        if matches!(answer, Ok(Ok(_))) {
            return true;
        }
    }
    false
}

#[tokio::test]
async fn webrtc_goes_on_from_the_next_address() {
    let echo = udp_echo().await;
    let far = Destination::from(SocketAddr::new(FAR.into(), echo.address.port()));
    let (gateway, _listener, token, engine) = route().await;
    let association = engine.associate().await.expect("association");
    assert!(heard(&association, &far, WEBRTC).await);
    let before = echo.seen.all().last().cloned();
    assert!(gateway.routes().exit_moved(&token));
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(
        heard(&association, &far, WEBRTC).await,
        "the engine's association ended"
    );
    assert_ne!(echo.seen.all().last().cloned(), before, "still the old way");
}

#[tokio::test]
async fn a_quic_connection_ends_when_it_pauses_after_the_move() {
    let echo = udp_echo().await;
    let far = Destination::from(SocketAddr::new(FAR.into(), echo.address.port()));
    let (gateway, _listener, token, engine) = route().await;
    let association = engine.associate().await.expect("association");
    assert!(heard(&association, &far, QUIC).await);
    let before = echo.seen.all().last().cloned();
    assert!(gateway.routes().exit_moved(&token));
    for _ in 0..6 {
        tokio::time::sleep(Duration::from_millis(500)).await;
        assert!(
            heard(&association, &far, b"more").await,
            "it ended while it was loading"
        );
    }
    assert_eq!(
        echo.seen.all().last().cloned(),
        before,
        "one connection, one way"
    );
    let ended = timeout(Duration::from_secs(6), association.closed()).await;
    assert!(ended.is_ok(), "the quiet connection stays open");
}
