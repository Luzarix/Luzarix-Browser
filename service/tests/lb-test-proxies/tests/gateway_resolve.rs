//! The gateway's RESOLVE (Tor's SOCKS5 extension 0xF0): the engine asks the route's way out for a name's address
//! instead of resolving it on its own computer. Behind a proxy the resolver at its far side is asked
//! (`gateway_names.rs`), only the names of this computer are answered here; nothing is answered without the route token.

mod common;

use common::{ECHO, settings, table};
use lb_api::methods::proxies::info::ProxyProtocol;
use lb_gateway::{Gateway, Limits, Way};
use lb_upstream::proxy_url::ProxyAddress;
use lb_upstream::{direct, for_proxy};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

/// Greeting with the login, then RESOLVE of `host`; the gateway's reply to the request (empty when the login
/// was refused).
async fn resolve(port: u16, token: &str, host: &str) -> Vec<u8> {
    let mut stream = TcpStream::connect(("127.0.0.1", port))
        .await
        .expect("connect");
    let mut message = vec![0x05, 0x01, 0x02, 0x01, token.len() as u8];
    message.extend_from_slice(token.as_bytes());
    message.push(0x00);
    message.extend_from_slice(&[0x05, 0xF0, 0x00, 0x03, host.len() as u8]);
    message.extend_from_slice(host.as_bytes());
    message.extend_from_slice(&[0x00, 0x00]);
    stream.write_all(&message).await.expect("write");
    // A refused login ends the connection with the request unread: Windows answers that with a reset.
    let mut greeting = [0u8; 4];
    if stream.read_exact(&mut greeting).await.is_err() || greeting[3] != 0x00 {
        return Vec::new();
    }
    let mut reply = vec![0u8; 10];
    stream.read_exact(&mut reply).await.expect("reply");
    reply
}

#[tokio::test]
async fn a_direct_route_resolves_names_for_the_engine() {
    let gateway = Gateway::new(Limits::default());
    let token = gateway
        .routes()
        .add("profile", Way::Upstream(direct(&settings(table()))));
    let listener = gateway.listen().await.expect("listener");
    let port = listener.address().port();
    // Succeeded, IPv4 127.0.0.1 (the test table's echo.test), port 0.
    assert_eq!(
        resolve(port, token.as_str(), ECHO).await,
        [5, 0, 0, 1, 127, 0, 0, 1, 0, 0]
    );
    // An unknown name: host unreachable.
    assert_eq!(resolve(port, token.as_str(), "nowhere.test").await[1], 0x04);
    // A name of the home network: the same, after the time Windows looks for it there.
    let begun = std::time::Instant::now();
    assert_eq!(resolve(port, token.as_str(), "printer").await[1], 0x04);
    assert!(begun.elapsed() > std::time::Duration::from_secs(2));
    // No route token, no answer.
    assert!(resolve(port, "guess", ECHO).await.is_empty());
}

#[tokio::test]
async fn a_route_behind_a_dead_proxy_knows_only_the_names_of_this_computer() {
    let proxy = ProxyAddress {
        protocol: ProxyProtocol::Http,
        host: "127.0.0.1".into(),
        port: 9,
        username: None,
        password: None,
    };
    let gateway = Gateway::new(Limits::default());
    let upstream = for_proxy(&proxy, &settings(table())).expect("upstream");
    let token = gateway.routes().add("profile", Way::Upstream(upstream));
    let listener = gateway.listen().await.expect("listener");
    let port = listener.address().port();
    // Host unreachable.
    assert_eq!(resolve(port, token.as_str(), ECHO).await[1], 0x04);
    for name in ["localhost", "app.localhost"] {
        assert_eq!(
            resolve(port, token.as_str(), name).await,
            [5, 0, 0, 1, 127, 0, 0, 1, 0, 0],
            "{name}"
        );
    }
}
