//! TCP through every proxy type and directly: names travel to the proxy unresolved (except SOCKS4), logins are
//! sent and wrong ones refused, silent and absent proxies give typed errors.

mod common;

use std::time::Duration;

use common::{
    ECHO, address, by_ip, by_name, echo_through, options, protocols, server, settings, table,
};
use lb_api::methods::proxies::info::ProxyProtocol;
use lb_test_proxies::echo::tcp_echo;
use lb_test_proxies::silent::silent_server;
use lb_upstream::{Timeouts, UpstreamError, direct, for_proxy};

#[tokio::test]
async fn every_proxy_type_carries_tcp_by_address_and_by_name() {
    let echo = tcp_echo().await;
    for protocol in protocols() {
        let proxy = server(protocol, options(None, false)).await;
        let names = table();
        let upstream = for_proxy(&address(protocol, &proxy, None), &settings(names.clone()))
            .expect("connector");
        echo_through(upstream.as_ref(), &by_ip(echo.address))
            .await
            .unwrap_or_else(|e| panic!("{protocol:?} by address: {e}"));
        echo_through(upstream.as_ref(), &by_name(echo.address))
            .await
            .unwrap_or_else(|e| panic!("{protocol:?} by name: {e}"));
        let named = format!("{ECHO}:{}", echo.address.port());
        let resolved_here = names.asked().iter().any(|n| n == ECHO);
        if protocol == ProxyProtocol::Socks4 {
            assert!(resolved_here, "SOCKS4 carries no names");
            assert!(!proxy.seen.all().contains(&named));
        } else {
            assert!(
                !resolved_here,
                "{protocol:?}: the target's name was resolved locally"
            );
            assert!(
                proxy.seen.all().contains(&named),
                "{protocol:?}: {:?}",
                proxy.seen.all()
            );
        }
    }
}

#[tokio::test]
async fn logins_are_sent_and_wrong_ones_refused() {
    let echo = tcp_echo().await;
    let login = Some(("user", "secret"));
    for protocol in protocols() {
        let proxy = server(protocol, options(login, false)).await;
        let good = for_proxy(&address(protocol, &proxy, login), &settings(table())).expect("good");
        echo_through(good.as_ref(), &by_ip(echo.address))
            .await
            .unwrap_or_else(|e| panic!("{protocol:?} with the right login: {e}"));
        if matches!(protocol, ProxyProtocol::Socks4 | ProxyProtocol::Socks4a) {
            let wrong = Some(("intruder", ""));
            let upstream = for_proxy(&address(protocol, &proxy, wrong), &settings(table()));
            let error = echo_through(upstream.expect("wrong").as_ref(), &by_ip(echo.address))
                .await
                .expect_err("a wrong user id");
            assert!(
                matches!(error, UpstreamError::Auth(_)),
                "{protocol:?}: {error}"
            );
            continue;
        }
        for login in [Some(("user", "wrong")), None] {
            let upstream = for_proxy(&address(protocol, &proxy, login), &settings(table()));
            let error = echo_through(upstream.expect("connector").as_ref(), &by_ip(echo.address))
                .await
                .expect_err("refused");
            assert!(
                matches!(error, UpstreamError::Auth(_)),
                "{protocol:?} {login:?}: {error}"
            );
        }
    }
}

#[tokio::test]
async fn direct_mode_resolves_names_itself() {
    let echo = tcp_echo().await;
    let names = table();
    let upstream = direct(&settings(names.clone()));
    echo_through(upstream.as_ref(), &by_name(echo.address))
        .await
        .expect("direct by name");
    assert_eq!(names.asked(), vec![ECHO.to_string()]);
    let error = echo_through(
        upstream.as_ref(),
        &lb_socks::Destination {
            address: lb_socks::Address::Domain("unknown.test".into()),
            port: 1,
        },
    )
    .await
    .expect_err("an unknown name");
    assert!(matches!(error, UpstreamError::Resolve(_)), "{error}");
}

#[tokio::test]
async fn a_silent_proxy_times_out_and_an_absent_one_is_unreachable() {
    let silent = silent_server().await;
    let mut quick = settings(table());
    quick.timeouts = Timeouts {
        connect: Duration::from_secs(2),
        handshake: Duration::from_millis(300),
        ..Timeouts::default()
    };
    for protocol in [
        ProxyProtocol::Http,
        ProxyProtocol::Socks4a,
        ProxyProtocol::Socks5,
    ] {
        let upstream = for_proxy(&address(protocol, &silent, None), &quick).expect("connector");
        let error = echo_through(upstream.as_ref(), &by_ip(silent.address))
            .await
            .expect_err("silence");
        assert!(
            matches!(error, UpstreamError::Timeout(_)),
            "{protocol:?}: {error}"
        );
    }
    let closed = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        listener.local_addr().expect("address")
    };
    let mut absent = address(ProxyProtocol::Socks5, &silent, None);
    absent.port = closed.port();
    // Windows retries a refused connection for about two seconds before reporting it.
    quick.timeouts.connect = Duration::from_secs(10);
    let upstream = for_proxy(&absent, &quick).expect("connector");
    let error = echo_through(upstream.as_ref(), &by_ip(closed))
        .await
        .expect_err("absent");
    assert!(matches!(error, UpstreamError::Unreachable(_)), "{error}");
}

#[tokio::test]
async fn a_target_that_refuses_is_reported_by_the_proxy() {
    let closed = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        listener.local_addr().expect("address")
    };
    for protocol in protocols() {
        let proxy = server(protocol, options(None, false)).await;
        let upstream =
            for_proxy(&address(protocol, &proxy, None), &settings(table())).expect("connector");
        let error = echo_through(upstream.as_ref(), &by_ip(closed))
            .await
            .expect_err("refused");
        // An HTTP proxy has one answer for a target that refuses and one it cannot reach.
        let expected = match protocol {
            ProxyProtocol::Http | ProxyProtocol::Https => {
                matches!(error, UpstreamError::Unreached(_))
            }
            _ => matches!(error, UpstreamError::Refused(_)),
        };
        assert!(expected, "{protocol:?}: {error}");
    }
}
