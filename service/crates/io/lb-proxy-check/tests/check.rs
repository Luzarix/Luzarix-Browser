//! A proxy that does not answer is a failed check, at once and without the GeoIP database; the system of its exit is
//! asked for once per address; rotation links succeed on 2xx only.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use lb_api::methods::proxies::info::{ProxyFailure, ProxyProtocol};
use lb_profile_schema::exit_system::ExitSystem;
use lb_proxy_check::{Setup, check, rotate};
use lb_socks::Destination;
use lb_upstream::{Associating, Connecting, Upstream, UpstreamError};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// An upstream that wants another password.
#[derive(Debug)]
struct Dead;

impl Upstream for Dead {
    fn connect<'a>(&'a self, _: &'a Destination) -> Connecting<'a> {
        Box::pin(async { Err(UpstreamError::Auth("wrong password".into())) })
    }

    fn associate(&self) -> Associating<'_> {
        Box::pin(async { Err(UpstreamError::UdpUnsupported) })
    }

    fn carries_udp(&self) -> bool {
        false
    }
}

#[tokio::test]
async fn a_dead_proxy_is_reported_without_waiting_for_the_database() {
    let mut setup = Setup::new(vec!["http://192.0.2.1/".into()]);
    setup.ipv6.clear();
    let asked = AtomicBool::new(false);
    let database = async {
        asked.store(true, Ordering::SeqCst);
        std::future::pending().await
    };
    let checking = check(Arc::new(Dead), ProxyProtocol::Socks5, &setup, database);
    let found = tokio::time::timeout(Duration::from_secs(5), checking)
        .await
        .expect("answered at once");
    assert_eq!(
        (found.ok, found.reason),
        (false, Some(ProxyFailure::Auth)),
        "{found:?}"
    );
    assert!(!asked.load(Ordering::SeqCst), "the database was asked for");
}

async fn answering(status: &'static str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let url = format!(
        "http://{}/rotate?key=1",
        listener.local_addr().expect("address")
    );
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let mut head = Vec::new();
            while !head.ends_with(b"\r\n\r\n") {
                let Ok(byte) = stream.read_u8().await else {
                    break;
                };
                head.push(byte);
            }
            let answer =
                format!("HTTP/1.1 {status}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            let _ = stream.write_all(answer.as_bytes()).await;
        }
    });
    url
}

#[tokio::test]
async fn rotation_links_succeed_on_success_only() {
    let limit = Duration::from_secs(5);
    rotate(&answering("200 OK").await, limit)
        .await
        .expect("rotated");
    assert!(
        rotate(&answering("500 Internal Server Error").await, limit)
            .await
            .is_err()
    );
    assert!(rotate("ftp://example.com/", limit).await.is_err());
}

/// An upstream without a proxy: connects itself.
#[derive(Debug)]
struct Open;

impl Upstream for Open {
    fn connect<'a>(&'a self, to: &'a Destination) -> Connecting<'a> {
        Box::pin(async move {
            let lb_socks::Address::V4(ip) = &to.address else {
                return Err(UpstreamError::Refused("not here".into()));
            };
            let stream = tokio::net::TcpStream::connect((*ip, to.port))
                .await
                .map_err(UpstreamError::Io)?;
            Ok(Box::new(stream) as _)
        })
    }

    fn associate(&self) -> Associating<'_> {
        Box::pin(async { Err(UpstreamError::UdpUnsupported) })
    }

    fn carries_udp(&self) -> bool {
        false
    }
}

/// Answers every request with `body` and counts them.
async fn telling(body: String) -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let url = format!("http://{}/", listener.local_addr().expect("address"));
    let asked = Arc::new(AtomicUsize::new(0));
    let count = asked.clone();
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let mut head = Vec::new();
            while !head.ends_with(b"\r\n\r\n") {
                let Ok(byte) = stream.read_u8().await else {
                    break;
                };
                head.push(byte);
            }
            if head.is_empty() {
                continue;
            }
            count.fetch_add(1, Ordering::SeqCst);
            let answer = format!("HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n{body}");
            let _ = stream.write_all(answer.as_bytes()).await;
        }
    });
    (url, asked)
}

#[tokio::test]
async fn the_system_of_the_exit_is_asked_for_once_per_address() {
    let (ip, _) = telling("192.0.2.7\n".into()).await;
    let options = r#"["mss","sackOK","timestamp","nop","wscale"]"#;
    let handshake = format!(r#"{{"tcpip":{{"tcp_syn":{{"ttl":51,"options":{options}}}}}}}"#);
    let (system, asked) = telling(handshake).await;
    let mut setup = Setup::new(vec![ip]);
    setup.ipv6.clear();
    setup.system = vec![system];
    let look = |setup: Setup| async move {
        check(Arc::new(Open), ProxyProtocol::Socks5, &setup, async {
            None
        })
        .await
    };
    let found = look(setup.clone()).await;
    assert_eq!(
        (found.ok, found.system),
        (true, Some(ExitSystem::Linux)),
        "{found:?}"
    );
    setup.known = Some((vec!["192.0.2.7".parse().expect("ip")], ExitSystem::Linux));
    assert_eq!(look(setup.clone()).await.system, Some(ExitSystem::Linux));
    assert_eq!(
        asked.load(Ordering::SeqCst),
        1,
        "the same address: not asked again"
    );
    setup.known = Some((vec!["192.0.2.8".parse().expect("ip")], ExitSystem::Windows));
    assert_eq!(look(setup).await.system, Some(ExitSystem::Linux));
    assert_eq!(asked.load(Ordering::SeqCst), 2, "another address: asked");
}

#[tokio::test]
async fn another_service_tells_the_system_when_the_first_is_silent() {
    let (ip, _) = telling("192.0.2.7\n".into()).await;
    let silent = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let silent = format!("http://{}/", silent.local_addr().expect("address"));
    let (failing, _) = telling("busy".into()).await;
    let lettered = r#"{"fp":{"ip_ttl":120,"tcp_options":"M1460,N,W8,N,N,S,"}}"#;
    let (other, _) = telling(lettered.into()).await;
    let mut setup = Setup::new(vec![ip]);
    setup.ipv6.clear();
    for first in [failing, silent] {
        setup.system = vec![first, other.clone()];
        let found = check(Arc::new(Open), ProxyProtocol::Socks5, &setup, async {
            None
        })
        .await;
        assert_eq!(found.system, Some(ExitSystem::Windows), "{found:?}");
    }
}
