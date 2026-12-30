//! A route through Tor behind the gateway: names go to the exit or to the resolver behind it, never to this computer's
//! DNS; there is no UDP; without Tor the engine gets errors and nothing goes another way. (The resolver of the tests
//! serves TLS with rustls, so these tests run on Windows.)

#![cfg(windows)]

mod common;

use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv4Addr};
use std::sync::Arc;
use std::time::Duration;

use common::{by_name, echo_through, engine, table};
use lb_api::methods::tor::status::TorProblem;
use lb_gateway::{Gateway, Limits, Resolver, Way};
use lb_socks::{Address, Destination};
use lb_test_proxies::FAR;
use lb_test_proxies::doh::doh_server;
use lb_test_proxies::echo::tcp_echo;
use lb_test_proxies::identity::root_pem;
use lb_test_proxies::tor::{Exit, FakeTor, Gate};
use lb_tor::network::Trouble;
use lb_tor::{Place, Tor};
use lb_upstream::{SystemNames, UpstreamError, dns_wire};
use tokio::net::UdpSocket;

const PATIENCE: Duration = Duration::from_secs(5);
const EXIT: Exit = Exit {
    country: "DE",
    address: "192.0.2.10",
};

/// A gateway whose resolver listens on `port` of this computer.
fn gateway(port: u16) -> Gateway {
    Gateway::with_resolver(
        Limits::default(),
        Resolver {
            addresses: vec![Destination {
                address: Address::V4(Ipv4Addr::LOCALHOST),
                port,
            }],
            name: "localhost".into(),
            extra_roots: vec![root_pem()],
            ..Resolver::default()
        },
    )
}

fn tor(gate: Gate) -> (Arc<FakeTor>, Arc<Tor>) {
    let network = FakeTor::with(&[EXIT], table(), gate);
    let tor = Tor::of(network.clone(), lb_tor::Limits::default());
    (network, tor)
}

/// Asks the DNS endpoint for `shop.test` and gives the answer, if one comes.
async fn asked(at: std::net::SocketAddr, patience: Duration) -> Option<Vec<u8>> {
    let query = dns_wire::query("shop.test", dns_wire::RecordType::A).expect("a name");
    let socket = UdpSocket::bind(("127.0.0.1", 0)).await.expect("bind");
    socket.send_to(&query, at).await.expect("send");
    let mut answer = vec![0u8; 1232];
    let received = tokio::time::timeout(patience, socket.recv(&mut answer)).await;
    let size = received.ok()?.ok()?;
    answer.truncate(size);
    Some(answer)
}

#[tokio::test]
async fn names_leave_through_the_circuit_only() {
    let shop = Ipv4Addr::new(203, 0, 113, 7);
    let known = BTreeMap::from([("shop.test".to_string(), vec![IpAddr::V4(shop)])]);
    let (resolver, site) = (doh_server(known).await, tcp_echo().await);
    let (network, tor) = tor(Gate::Open);
    let gateway = gateway(resolver.address.port());
    let way = Way::Upstream(Arc::new(tor.way(Place::Anywhere)));
    let token = gateway.routes().add("profile", way);
    let listener = gateway.listen().await.expect("listener");
    let before = SystemNames::lookups();

    let client = engine(&listener, &token);
    let target = by_name(site.address);
    echo_through(client.as_ref(), &target)
        .await
        .expect("through Tor");
    let endpoint = gateway.dns_endpoint(&token).await;
    let endpoint = endpoint.expect("ports").expect("route");
    let answer = asked(endpoint.address(), PATIENCE).await;
    let answer = answer.expect("an answer");
    assert!(answer.ends_with(&shop.octets()), "{answer:?}");

    let site = format!(
        "1 {} {}:{}",
        EXIT.address,
        common::ECHO,
        site.address.port()
    );
    let names = format!("1 {} {}", EXIT.address, resolver.address);
    assert_eq!(network.seen.all(), [site, names], "the profile's circuit");
    assert_eq!(SystemNames::lookups(), before, "this computer's DNS");
    let udp = client.associate().await;
    assert!(udp.is_err(), "Tor carries no UDP");
}

#[tokio::test]
async fn without_tor_nothing_leaves() {
    let known = BTreeMap::from([("shop.test".to_string(), Vec::new())]);
    let (resolver, site) = (doh_server(known).await, tcp_echo().await);
    let (network, tor) = tor(Gate::Open);
    let gateway = gateway(resolver.address.port());
    let way = Way::Upstream(Arc::new(tor.way(Place::Anywhere)));
    let token = gateway.routes().add("profile", way);
    let listener = gateway.listen().await.expect("listener");
    let client = engine(&listener, &token);
    let target = by_name(site.address);
    echo_through(client.as_ref(), &target)
        .await
        .expect("through Tor");
    let reached = (network.seen.all().len(), site.seen.all().len());

    // The next circuit: Tor lets nobody in any more.
    let refusal = Trouble {
        problem: TorProblem::Blocked,
        detail: "no relay answered".into(),
    };
    let (closed, tor) = self::tor(Gate::Refuses(refusal));
    let shut = Way::Upstream(Arc::new(tor.way(Place::Anywhere)));
    assert!(gateway.routes().replace(&token, shut));
    let far = Destination {
        address: Address::V4(FAR),
        port: site.address.port(),
    };
    for target in [far, by_name(site.address)] {
        let error = echo_through(client.as_ref(), &target).await;
        let error = error.expect_err("refused");
        let told = matches!(
            error,
            UpstreamError::Refused(_) | UpstreamError::Unreached(_)
        );
        assert!(told, "{error}");
    }
    let endpoint = gateway.dns_endpoint(&token).await;
    let endpoint = endpoint.expect("ports").expect("route");
    let answer = asked(endpoint.address(), Duration::from_secs(2)).await;
    let failed = |answer: &Vec<u8>| answer[3] & 0x0F != 0;
    assert!(answer.as_ref().is_none_or(failed), "{answer:?}");
    assert!(resolver.seen.all().is_empty() && closed.seen.all().is_empty());
    let after = (network.seen.all().len(), site.seen.all().len());
    assert_eq!(after, reached, "nothing went another way");
}
