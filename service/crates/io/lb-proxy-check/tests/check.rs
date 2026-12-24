//! A proxy that does not answer is a failed check, at once and without the GeoIP database; rotation links succeed on
//! 2xx only.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use lb_api::methods::proxies::info::{ProxyFailure, ProxyProtocol};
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
    let setup = Setup::new(vec!["http://192.0.2.1/".into()]);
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
