//! A profile's way through Tor: one circuit for everything it opens, none shared with another profile, and never another
//! way out.

mod common;

use std::sync::Arc;
use std::time::Duration;

use common::{by_ip, by_name, echo_through, table};
use lb_api::methods::tor::status::{TorProblem, TorStage};
use lb_profile_schema::locale::CountryCode;
use lb_socks::{Address, Destination};
use lb_test_proxies::echo::tcp_echo;
use lb_test_proxies::tor::{Exit, FakeTor, Gate};
use lb_tor::network::Trouble;
use lb_tor::{Limits, Place, Tor, TorWay};
use lb_upstream::{Upstream, UpstreamError};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

const GERMAN: Exit = Exit {
    country: "DE",
    address: "192.0.2.10",
};
const GERMAN_TOO: Exit = Exit {
    country: "DE",
    address: "192.0.2.11",
};
const SWISS: Exit = Exit {
    country: "CH",
    address: "192.0.2.20",
};

fn only(country: &str) -> Place {
    Place::Only(CountryCode(country.into()))
}

fn network(exits: &[Exit], gate: Gate) -> (Arc<FakeTor>, Arc<Tor>) {
    let network = FakeTor::with(exits, table(), gate);
    let tor = Tor::of(network.clone(), Limits::default());
    (network, tor)
}

/// The circuits of the connections made so far.
fn circuits(network: &FakeTor) -> Vec<String> {
    let seen = network.seen.all().into_iter();
    let words = |entry: String| entry.split(' ').take(2).collect::<Vec<_>>().join(" ");
    seen.map(words).collect()
}

async fn refused(way: &TorWay, target: &Destination) -> UpstreamError {
    match way.connect(target).await {
        Ok(_) => panic!("{target:?} was opened"),
        Err(error) => error,
    }
}

#[tokio::test]
async fn a_profile_keeps_its_circuit_and_shares_it_with_nobody() {
    let site = tcp_echo().await;
    let (network, tor) = network(&[GERMAN, SWISS, GERMAN_TOO], Gate::Open);
    let (one, two) = (tor.way(only("DE")), tor.way(only("DE")));
    let target = by_name(site.address);
    let all = tokio::join!(
        echo_through(&one, &target),
        echo_through(&one, &target),
        echo_through(&two, &target),
        echo_through(&one, &target),
    );
    for opened in [all.0, all.1, all.2, all.3] {
        opened.expect("through Tor");
    }
    assert_eq!(network.built(), 2, "a circuit for each profile");
    // Whose circuit was built first is left to chance.
    let used = circuits(&network);
    let first = used.iter().filter(|circuit| *circuit == "1 192.0.2.10");
    assert!(matches!(first.count(), 1 | 3), "{used:?}");
    assert_eq!(used.len(), 4);
}

#[tokio::test(start_paused = true)]
async fn nothing_is_opened_before_the_client_is_connected() {
    let site = tcp_echo().await;
    let (network, tor) = network(&[GERMAN], Gate::Closed);
    let way = tor.way(Place::Anywhere);
    let target = by_ip(site.address);
    let waits = tokio::time::timeout(Duration::from_secs(20), way.connect(&target));
    assert!(waits.await.is_err(), "it waits");
    assert_eq!(tor.state().stage, TorStage::Connecting);
    network.reaches(40);
    tokio::time::sleep(Duration::from_secs(80)).await;
    assert_eq!(
        (tor.state().stage, tor.state().percent),
        (TorStage::Connecting, 40)
    );

    // It gets no further: given up, and the connection fails. The next one tries again.
    assert!(matches!(
        refused(&way, &target).await,
        UpstreamError::Unreachable(_)
    ));
    assert_eq!(tor.state().stage, TorStage::Failed);
    network.set(Gate::Refuses(Trouble {
        problem: TorProblem::Blocked,
        detail: "no relay answered".into(),
    }));
    let error = refused(&way, &target).await.to_string();
    assert!(
        error.contains("does not let connections to Tor through"),
        "{error}"
    );
    assert_eq!(tor.state().problem, Some(TorProblem::Blocked));
    assert!(site.seen.all().is_empty(), "nothing went another way");
    assert!(network.seen.all().is_empty());

    network.set(Gate::Open);
    way.opened().await.expect("the next try");
    assert_eq!(tor.state().stage, TorStage::Ready);
}

#[tokio::test]
async fn a_broken_circuit_ends_its_connections_and_the_next_one_stays_in_the_country() {
    let site = tcp_echo().await;
    let (network, tor) = network(&[GERMAN, SWISS, GERMAN_TOO], Gate::Open);
    let way = tor.way(only("DE"));
    let target = by_ip(site.address);
    let mut stream = way.connect(&target).await.expect("open");
    let mut openings = way.openings();
    network.breaks();
    let mut rest = Vec::new();
    let read = tokio::time::timeout(Duration::from_secs(5), stream.read_to_end(&mut rest));
    assert!(read.await.is_ok(), "the connection ended");
    echo_through(&way, &target).await.expect("the next circuit");
    assert_eq!(circuits(&network), ["1 192.0.2.10", "2 192.0.2.11"]);
    assert!(openings.has_changed().expect("the way lives"), "it is told");
    openings.mark_unchanged();
    echo_through(&way, &target).await.expect("the same circuit");
    assert!(!openings.has_changed().expect("the way lives"));
}

#[tokio::test]
async fn another_exit_ends_what_is_open_and_stays_in_the_country() {
    let site = tcp_echo().await;
    let (network, tor) = network(&[GERMAN, SWISS, GERMAN_TOO], Gate::Open);
    let way = tor.way(only("DE"));
    let target = by_ip(site.address);
    let mut stream = way.connect(&target).await.expect("open");
    way.change_exit().await.expect("another exit");
    let _ = stream.write_all(b"late").await;
    let mut rest = Vec::new();
    let read = tokio::time::timeout(Duration::from_secs(5), stream.read_to_end(&mut rest));
    assert!(read.await.is_ok(), "the connection ended");
    assert!(rest.is_empty());
    echo_through(&way, &target).await.expect("from the other");
    assert_eq!(circuits(&network), ["1 192.0.2.10", "2 192.0.2.11"]);
}

#[tokio::test]
async fn a_country_with_one_exit_has_no_other_address() {
    let site = tcp_echo().await;
    let (_, tor) = network(&[GERMAN, SWISS], Gate::Open);
    let (swiss, none) = (tor.way(only("CH")), tor.way(only("AQ")));
    let target = by_ip(site.address);
    echo_through(&swiss, &target).await.expect("open");
    let error = swiss.change_exit().await.expect_err("the only one");
    assert!(error.contains("no other exit"), "{error}");
    echo_through(&swiss, &target)
        .await
        .expect("the way stays as it was");
    let error = refused(&none, &target).await.to_string();
    assert!(error.contains("Tor has no exit in AQ"), "{error}");
    let rather = tor.way(Place::Rather(CountryCode("AQ".into())));
    echo_through(&rather, &target)
        .await
        .expect("elsewhere then");
}

#[tokio::test]
async fn what_tor_does_not_carry_is_refused_at_once() {
    let (network, tor) = network(&[GERMAN], Gate::Open);
    let way = tor.way(Place::Anywhere);
    assert!(!way.carries_udp() && !way.carries_ipv6() && !way.reaches_this_computer());
    let udp = way.associate().await;
    assert!(matches!(udp, Err(UpstreamError::UdpUnsupported)));
    let to = |address| Destination { address, port: 443 };
    let six = to(Address::V6("2001:db8::1".parse().expect("address")));
    assert!(matches!(
        refused(&way, &six).await,
        UpstreamError::Unreachable(_)
    ));
    for name in ["example.onion", "a.example.ONION."] {
        let onion = to(Address::Domain(name.into()));
        assert!(matches!(
            refused(&way, &onion).await,
            UpstreamError::Resolve(_)
        ));
    }
    assert!(network.seen.all().is_empty(), "nobody was asked");
}

#[tokio::test(start_paused = true)]
async fn the_client_rests_when_nobody_needs_it() {
    let (network, tor) = network(&[GERMAN], Gate::Open);
    let rests = || network.rests.load(std::sync::atomic::Ordering::Relaxed);
    let first = tor.way(Place::Anywhere);
    first.opened().await.expect("connected");
    tokio::time::sleep(Duration::from_secs(600)).await;
    assert_eq!((tor.state().stage, rests()), (TorStage::Ready, 0), "in use");
    drop(first);
    tokio::time::sleep(Duration::from_secs(30)).await;
    let second = tor.way(Place::Anywhere);
    tokio::time::sleep(Duration::from_secs(120)).await;
    assert_eq!(
        (tor.state().stage, rests()),
        (TorStage::Ready, 0),
        "used again in time"
    );
    drop(second);
    tokio::time::sleep(Duration::from_secs(120)).await;
    assert_eq!((tor.state().stage, rests()), (TorStage::Off, 1));
    let third = tor.way(Place::Anywhere);
    third.opened().await.expect("connected again");
    assert_eq!(tor.state().stage, TorStage::Ready);
}
