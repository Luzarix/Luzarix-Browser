//! The DNS endpoint of a route whose proxy carries no UDP: a query that the engine's DNS client sends straight to the
//! endpoint leaves through the proxy as a TCP tunnel to the resolver, while the same datagram through the gateway's
//! relay is refused. The engine must therefore ask the endpoint itself (ADR 0006). The whole way to a resolver behind
//! the proxy and back: `gateway_names.rs`.

mod common;

use std::net::SocketAddr;
use std::time::Duration;

use common::{settings, table};
use lb_api::methods::proxies::info::ProxyProtocol;
use lb_gateway::{Gateway, Limits, Way};
use lb_upstream::for_proxy;
use lb_upstream::proxy_url::ProxyAddress;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream, UdpSocket};
use tokio::sync::mpsc;

const PATIENCE: Duration = Duration::from_secs(5);

/// A query for the address of `shop.test`.
const QUERY: &[u8] =
    b"\x12\x34\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x04shop\x04test\x00\x00\x01\x00\x01";

/// An HTTP proxy that tells the request line of every client and opens no tunnel: nothing leaves the computer.
async fn closed_http_proxy() -> (SocketAddr, mpsc::UnboundedReceiver<String>) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).await.expect("bind");
    let address = listener.local_addr().expect("address");
    let (requests, seen) = mpsc::unbounded_channel();
    tokio::spawn(async move {
        while let Ok((mut client, _)) = listener.accept().await {
            let line = request_line(&mut client).await;
            let refusal = b"HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\n\r\n";
            let _ = client.write_all(refusal).await;
            if requests.send(line).is_err() {
                return;
            }
        }
    });
    (address, seen)
}

/// The first line of a request whose head is read to its end.
async fn request_line(client: &mut TcpStream) -> String {
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        match client.read_u8().await {
            Ok(byte) => head.push(byte),
            Err(_) => break,
        }
    }
    let head = String::from_utf8_lossy(&head);
    head.lines().next().unwrap_or_default().to_string()
}

/// Every try is a tunnel to the resolver, at its other address each time one is refused.
async fn asked_at_both_addresses(seen: &mut mpsc::UnboundedReceiver<String>) {
    for address in ["1.1.1.1", "1.0.0.1"].repeat(2) {
        let tunnel = tokio::time::timeout(PATIENCE, seen.recv()).await;
        assert_eq!(
            tunnel.expect("in time").expect("a request"),
            format!("CONNECT {address}:443 HTTP/1.1")
        );
    }
}

#[tokio::test]
async fn a_query_reaches_the_resolver_through_a_proxy_without_udp() {
    let (proxy, mut seen) = closed_http_proxy().await;
    let upstream = for_proxy(
        &ProxyAddress {
            protocol: ProxyProtocol::Http,
            host: "localhost".into(),
            port: proxy.port(),
            username: None,
            password: None,
        },
        &settings(table()),
    )
    .expect("proxy");
    assert!(!upstream.carries_udp());

    let gateway = Gateway::new(Limits::default());
    let token = gateway.routes().add("profile", Way::Upstream(upstream));
    let endpoint = gateway
        .dns_endpoint(&token)
        .await
        .expect("ports")
        .expect("route");

    let over_udp = UdpSocket::bind(("127.0.0.1", 0)).await.expect("bind");
    over_udp
        .send_to(QUERY, endpoint.address())
        .await
        .expect("send");
    asked_at_both_addresses(&mut seen).await;

    let mut over_tcp = TcpStream::connect(endpoint.address())
        .await
        .expect("connect");
    let mut framed = (QUERY.len() as u16).to_be_bytes().to_vec();
    framed.extend_from_slice(QUERY);
    over_tcp.write_all(&framed).await.expect("write");
    asked_at_both_addresses(&mut seen).await;
}
