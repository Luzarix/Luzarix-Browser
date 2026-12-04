//! Many checks run in parallel, never more than the limit at once; a proxy that does not answer is a failed check;
//! rotation links succeed on 2xx only.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use lb_api::methods::proxies::info::ProxyProtocol;
use lb_proxy_check::{Setup, check_many, rotate};
use lb_socks::Destination;
use lb_upstream::{Associating, Connecting, Upstream, UpstreamError};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// An upstream whose connections take 50 ms and fail; it counts how many are open at once.
#[derive(Debug, Default)]
struct Slow {
    now: AtomicUsize,
    most: AtomicUsize,
}

impl Upstream for Slow {
    fn connect<'a>(&'a self, _: &'a Destination) -> Connecting<'a> {
        Box::pin(async move {
            let open = self.now.fetch_add(1, Ordering::SeqCst) + 1;
            self.most.fetch_max(open, Ordering::SeqCst);
            tokio::time::sleep(Duration::from_millis(50)).await;
            self.now.fetch_sub(1, Ordering::SeqCst);
            Err(UpstreamError::Refused("test".into()))
        })
    }

    fn associate(&self) -> Associating<'_> {
        Box::pin(async { Err(UpstreamError::UdpUnsupported) })
    }

    fn carries_udp(&self) -> bool {
        false
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn checks_run_in_parallel_within_the_limit() {
    let slow = Arc::new(Slow::default());
    let setup = Arc::new(Setup::new(vec!["http://192.0.2.1/".into()], None));
    let jobs = (0..12)
        .map(|n| (n, slow.clone() as Arc<dyn Upstream>, ProxyProtocol::Socks5))
        .collect();
    let results = check_many(jobs, setup, 3).await;
    assert_eq!(results.len(), 12);
    assert!(
        results
            .iter()
            .all(|(_, check)| !check.ok && check.error.is_some())
    );
    let most = slow.most.load(Ordering::SeqCst);
    // Each check opens two connections at once (latency and one service).
    assert!((4..=6).contains(&most), "{most} connections at once");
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
