//! The gateway: only a route token gets through; a blocked route or a failing upstream is refused and never
//! becomes a direct connection; changing or ending a route cuts its sessions; traffic is counted per route.

mod common;

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use common::{ECHO, address, by_ip, by_name, echo_through, options, settings, table};
use lb_api::methods::proxies::info::ProxyProtocol;
use lb_gateway::{Gateway, Limits, Listener, Token, Way};
use lb_test_proxies::echo::tcp_echo;
use lb_test_proxies::socks5::socks5_proxy;
use lb_upstream::proxy_url::ProxyAddress;
use lb_upstream::{Upstream, UpstreamError, direct, for_proxy};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// A gateway with one route and one listener.
async fn gateway(way: Way, limits: Limits) -> (Gateway, Listener, Token) {
    let gateway = Gateway::new(limits);
    let token = gateway.routes().add("profile", way);
    let listener = gateway.listen().await.expect("listener");
    assert!(listener.address().ip().is_loopback());
    (gateway, listener, token)
}

/// The engine's side: a SOCKS5 client of the gateway logging in with `token`.
fn engine(listener: &Listener, token: Option<&str>) -> Arc<dyn Upstream> {
    let address = ProxyAddress {
        protocol: ProxyProtocol::Socks5,
        host: "127.0.0.1".into(),
        port: listener.address().port(),
        username: token.map(str::to_string),
        password: token.map(|_| String::new()),
    };
    for_proxy(&address, &settings(table())).expect("client")
}

fn direct_way() -> Way {
    Way::Upstream(direct(&settings(table())))
}

#[tokio::test]
async fn only_a_known_token_gets_through() {
    let echo = tcp_echo().await;
    let (_gateway, listener, token) = gateway(direct_way(), Limits::default()).await;
    echo_through(
        engine(&listener, Some(token.as_str())).as_ref(),
        &by_ip(echo.address),
    )
    .await
    .expect("the profile's engine");
    for intruder in [None, Some("guess"), Some("")] {
        let error = echo_through(engine(&listener, intruder).as_ref(), &by_ip(echo.address))
            .await
            .expect_err("refused");
        assert!(
            matches!(error, UpstreamError::Auth(_)),
            "{intruder:?}: {error}"
        );
    }
    assert_eq!(echo.seen.all().len(), 1, "only the profile's connection");
}

#[tokio::test]
async fn a_failing_upstream_never_becomes_a_direct_connection() {
    let echo = tcp_echo().await;
    let closed = std::net::TcpListener::bind("127.0.0.1:0")
        .expect("bind")
        .local_addr()
        .expect("address");
    let login = Some(("user", "secret"));
    let guarded = socks5_proxy(options(login, false)).await;
    let mut down = address(ProxyProtocol::Socks5, &guarded, None);
    down.port = closed.port();
    let wrong_login = address(ProxyProtocol::Socks5, &guarded, Some(("user", "wrong")));
    let way_of = |proxy| Way::Upstream(for_proxy(proxy, &settings(table())).expect("proxy"));
    // Each with the reply the engine makes its error of (docs/reference/network.md).
    let ways = [
        (way_of(&down), "NetworkUnreachable"),
        (way_of(&wrong_login), "NetworkUnreachable"),
        (
            Way::Blocked("the profile's proxy is missing".into()),
            "NotAllowed",
        ),
    ];
    for (way, reply) in ways {
        let (gateway, listener, token) = gateway(way, Limits::default()).await;
        let client = engine(&listener, Some(token.as_str()));
        let mut told = String::new();
        for target in [by_ip(echo.address), by_name(echo.address)] {
            let error = echo_through(client.as_ref(), &target)
                .await
                .expect_err("refused");
            let refused = matches!(
                error,
                UpstreamError::Refused(_) | UpstreamError::Unreached(_)
            );
            assert!(refused, "{error}");
            told = error.to_string();
        }
        assert!(told.contains(reply), "{told}");
        let route = gateway.routes().get(token.as_str()).expect("route");
        assert_eq!(route.traffic.snapshot().refused, 2);
    }
    assert!(
        echo.seen.all().is_empty(),
        "a connection reached the target: {:?}",
        echo.seen.all()
    );
}

#[tokio::test]
async fn a_target_the_proxy_loses_once_is_reached_on_the_next_try() {
    let echo = tcp_echo().await;
    let options = options(None, false);
    let refusals = options.refusals.clone();
    let proxy = socks5_proxy(options).await;
    let way = for_proxy(
        &address(ProxyProtocol::Socks5, &proxy, None),
        &settings(table()),
    );
    let way = Way::Upstream(way.expect("proxy"));
    let (_gateway, listener, token) = gateway(way, Limits::default()).await;
    let client = engine(&listener, Some(token.as_str()));
    refusals.store(1, Ordering::Relaxed);
    let reached = echo_through(client.as_ref(), &by_name(echo.address)).await;
    reached.expect("the next try");
    refusals.store(2, Ordering::Relaxed);
    let error = echo_through(client.as_ref(), &by_name(echo.address)).await;
    let error = error.expect_err("two tries only");
    assert!(matches!(error, UpstreamError::Unreached(_)), "{error}");
    assert_eq!(proxy.seen.all().len(), 4);
}

#[tokio::test]
async fn changing_or_ending_a_route_cuts_its_sessions() {
    let echo = tcp_echo().await;
    let (gateway, listener, token) = gateway(direct_way(), Limits::default()).await;
    let client = engine(&listener, Some(token.as_str()));
    for step in ["replace", "remove"] {
        if step == "remove" {
            assert!(gateway.routes().replace(&token, direct_way()));
        }
        let mut tunnel = client.connect(&by_ip(echo.address)).await.expect("tunnel");
        tunnel.write_all(b"ping").await.expect("write");
        let mut back = [0u8; 4];
        tunnel.read_exact(&mut back).await.expect("echo");
        match step {
            "replace" => assert!(
                gateway
                    .routes()
                    .replace(&token, Way::Blocked("proxy down".into()))
            ),
            _ => assert!(gateway.routes().remove(&token).is_some()),
        }
        let mut rest = [0u8; 16];
        let read = tokio::time::timeout(Duration::from_secs(2), tunnel.read(&mut rest))
            .await
            .expect("the session ended in time");
        assert!(matches!(read, Ok(0) | Err(_)), "{step}: {read:?}");
        let error = echo_through(client.as_ref(), &by_ip(echo.address))
            .await
            .expect_err("no way out");
        let expected = if step == "replace" {
            matches!(error, UpstreamError::Refused(_))
        } else {
            matches!(error, UpstreamError::Auth(_))
        };
        assert!(expected, "{step}: {error}");
    }
}

#[tokio::test]
async fn traffic_is_counted_per_route() {
    let echo = tcp_echo().await;
    let (gateway, listener, token) = gateway(direct_way(), Limits::default()).await;
    let client = engine(&listener, Some(token.as_str()));
    let payload = vec![7u8; 100_000];
    {
        let mut tunnel = client.connect(&by_ip(echo.address)).await.expect("tunnel");
        tunnel.write_all(&payload).await.expect("write");
        let mut back = vec![0u8; payload.len()];
        tunnel.read_exact(&mut back).await.expect("echo");
    }
    let route = gateway.routes().get(token.as_str()).expect("route");
    for _ in 0..100 {
        if route.traffic.snapshot().open == 0 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let counted = route.traffic.snapshot();
    assert_eq!((counted.sent, counted.received), (100_000, 100_000));
    assert_eq!((counted.opened, counted.open, counted.refused), (1, 0, 0));
}

#[tokio::test]
async fn a_proxy_route_forwards_names_and_the_session_limit_holds() {
    let echo = tcp_echo().await;
    let proxy = socks5_proxy(options(None, false)).await;
    let names = table();
    let upstream = for_proxy(
        &address(ProxyProtocol::Socks5, &proxy, None),
        &settings(names.clone()),
    )
    .expect("proxy");
    let limits = Limits {
        sessions: 1,
        ..Limits::default()
    };
    let (_gateway, listener, token) = gateway(Way::Upstream(upstream), limits).await;
    let client = engine(&listener, Some(token.as_str()));
    let held = client
        .connect(&by_name(echo.address))
        .await
        .expect("one session");
    let named = format!("{ECHO}:{}", echo.address.port());
    assert!(proxy.seen.all().contains(&named), "{:?}", proxy.seen.all());
    assert!(
        !names.asked().iter().any(|n| n == ECHO),
        "resolved by the gateway"
    );
    let error = echo_through(client.as_ref(), &by_ip(echo.address))
        .await
        .expect_err("over the limit");
    assert!(
        matches!(error, UpstreamError::Protocol(_) | UpstreamError::Io(_)),
        "{error}"
    );
    drop(held);
}
