//! Loopback throughput of the gateway, both ways, and the allocations made while the bytes flow.
//!
//! `cargo run --release -p lb-gateway-bench [-- <MiB per direction>]` (default 2048). The engine's side is the SOCKS5
//! client of `lb-upstream`, the route is direct, the far end a local sink (upload) or source (download). Target:
//! at least 1 Gbit/s each way and no allocation per chunk (the count stays flat as the size grows).

#![forbid(unsafe_code)]

use std::alloc::System;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Instant;

use lb_api::methods::proxies::info::ProxyProtocol;
use lb_gateway::{Gateway, Limits, Way};
use lb_socks::{Address, Destination};
use lb_upstream::proxy_url::ProxyAddress;
use lb_upstream::{Settings, Upstream, direct, for_proxy};
use stats_alloc::{INSTRUMENTED_SYSTEM, Region, StatsAlloc};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

#[global_allocator]
static GLOBAL: &StatsAlloc<System> = &INSTRUMENTED_SYSTEM;

const CHUNK: usize = 64 * 1024;

/// A server that reads everything, then answers with the byte count.
async fn sink() -> SocketAddr {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .expect("bind");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            tokio::spawn(async move {
                let mut buffer = vec![0u8; CHUNK];
                let mut total = 0u64;
                while let Ok(read) = stream.read(&mut buffer).await {
                    if read == 0 {
                        break;
                    }
                    total += read as u64;
                }
                let _ = stream.write_all(&total.to_be_bytes()).await;
            });
        }
    });
    address
}

/// A server that sends the number of bytes the client asks for, then closes.
async fn source() -> SocketAddr {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .expect("bind");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            tokio::spawn(async move {
                let wanted = stream.read_u64().await.unwrap_or(0);
                let buffer = vec![0x5Au8; CHUNK];
                let mut sent = 0u64;
                while sent < wanted {
                    let size = CHUNK.min((wanted - sent) as usize);
                    if stream.write_all(&buffer[..size]).await.is_err() {
                        return;
                    }
                    sent += size as u64;
                }
            });
        }
    });
    address
}

fn target(at: SocketAddr) -> Destination {
    Destination {
        address: Address::V4(Ipv4Addr::LOCALHOST),
        port: at.port(),
    }
}

async fn upload(engine: &dyn Upstream, to: SocketAddr, bytes: u64) -> f64 {
    let mut tunnel = engine.connect(&target(to)).await.expect("tunnel");
    let buffer = vec![0xA5u8; CHUNK];
    let started = Instant::now();
    let mut sent = 0u64;
    while sent < bytes {
        tunnel.write_all(&buffer).await.expect("write");
        sent += CHUNK as u64;
    }
    tunnel.shutdown().await.expect("shutdown");
    let received = tunnel.read_u64().await.expect("count");
    assert_eq!(received, sent, "every byte arrived");
    gigabits(sent, started)
}

async fn download(engine: &dyn Upstream, from: SocketAddr, bytes: u64) -> f64 {
    let mut tunnel = engine.connect(&target(from)).await.expect("tunnel");
    tunnel.write_u64(bytes).await.expect("ask");
    let mut buffer = vec![0u8; CHUNK];
    let started = Instant::now();
    let mut received = 0u64;
    while received < bytes {
        let read = tunnel.read(&mut buffer).await.expect("read");
        assert!(read > 0, "the stream ended early");
        received += read as u64;
    }
    gigabits(received, started)
}

fn gigabits(bytes: u64, started: Instant) -> f64 {
    bytes as f64 * 8.0 / started.elapsed().as_secs_f64() / 1e9
}

#[tokio::main]
async fn main() {
    let mebibytes: u64 = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(2048);
    let bytes = mebibytes * 1024 * 1024;
    let gateway = Gateway::new(Limits::default());
    let token = gateway
        .routes()
        .add("bench", Way::Upstream(direct(&Settings::default())));
    let listener = gateway.listen().await.expect("listener");
    let address = ProxyAddress {
        protocol: ProxyProtocol::Socks5,
        host: "127.0.0.1".into(),
        port: listener.address().port(),
        username: Some(token.as_str().to_string()),
        password: Some(String::new()),
    };
    let engine: Arc<dyn Upstream> = for_proxy(&address, &Settings::default()).expect("client");
    let (to, from) = (sink().await, source().await);
    let _warm = upload(engine.as_ref(), to, 16 * CHUNK as u64).await;
    let region = Region::new(GLOBAL);
    let up = upload(engine.as_ref(), to, bytes).await;
    let down = download(engine.as_ref(), from, bytes).await;
    let made = region.change();
    let chunks = 2 * bytes / CHUNK as u64;
    println!("{mebibytes} MiB each way through the gateway (direct route, loopback)");
    println!("upload   {up:6.2} Gbit/s");
    println!("download {down:6.2} Gbit/s");
    println!(
        "allocations while measuring: {} for {chunks} chunks of 64 KiB",
        made.allocations
    );
    let flat = (made.allocations as u64) < chunks / 100;
    let fast = up >= 1.0 && down >= 1.0;
    println!(
        "target: >= 1 Gbit/s each way: {}; no allocation per chunk: {}",
        if fast { "met" } else { "NOT met" },
        if flat { "met" } else { "NOT met" }
    );
    if !(fast && flat) {
        std::process::exit(1);
    }
}
