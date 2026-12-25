//! The CONNECT request a proxy receives and how its answers are read: success leaves the tunnel's first bytes
//! unread, 407 is a login failure, other codes are refusals, anything else is a protocol error.

use std::net::Ipv6Addr;

use lb_socks::{Address, Destination};
use lb_upstream::http_connect::{authority, handshake};
use lb_upstream::{Credentials, UpstreamError, UpstreamResult};
use tokio::io::{AsyncReadExt, AsyncWriteExt, duplex};

/// Whether an error is of the expected kind.
type Expected = fn(&UpstreamError) -> bool;

fn target(address: Address) -> Destination {
    Destination { address, port: 443 }
}

/// Runs the handshake against a proxy that answers `answer`; returns the result, the request and the stream's
/// next bytes.
async fn exchange(
    answer: &'static [u8],
    login: Option<Credentials>,
) -> (UpstreamResult<()>, String, Vec<u8>) {
    let (mut client, mut proxy) = duplex(4096);
    let server = tokio::spawn(async move {
        let mut request = Vec::new();
        while !request.ends_with(b"\r\n\r\n") {
            request.push(proxy.read_u8().await.expect("request"));
        }
        proxy.write_all(answer).await.expect("answer");
        String::from_utf8(request).expect("text")
    });
    let destination = target(Address::Domain("example.com".into()));
    let result = handshake(&mut client, &destination, login.as_ref()).await;
    let request = server.await.expect("server");
    let mut rest = Vec::new();
    if result.is_ok() {
        let _ = client.read_to_end(&mut rest).await;
    }
    (result, request, rest)
}

#[tokio::test]
async fn success_keeps_the_tunnel_bytes() {
    let (result, request, rest) =
        exchange(b"HTTP/1.1 200 Connection established\r\n\r\nTUNNEL", None).await;
    result.expect("success");
    assert_eq!(rest, b"TUNNEL");
    assert!(request.starts_with("CONNECT example.com:443 HTTP/1.1\r\nHost: example.com:443\r\n"));
    assert!(!request.contains("Proxy-Authorization"));
}

#[tokio::test]
async fn a_login_is_sent_as_basic() {
    let login = Credentials {
        username: "user".into(),
        password: "secret".into(),
    };
    let (result, request, _) = exchange(b"HTTP/1.0 200 OK\r\n\r\n", Some(login)).await;
    result.expect("success");
    assert!(request.contains("Proxy-Authorization: Basic dXNlcjpzZWNyZXQ=\r\n"));
}

#[tokio::test]
async fn failures_are_typed() {
    let cases: [(&'static [u8], Expected); 5] = [
        (b"HTTP/1.1 407 Proxy Authentication Required\r\n\r\n", |e| {
            matches!(e, UpstreamError::Auth(_))
        }),
        (b"HTTP/1.1 403 Forbidden\r\n\r\n", |e| {
            matches!(e, UpstreamError::Refused(_))
        }),
        (b"HTTP/1.1 502 Bad Gateway\r\n\r\n", |e| {
            matches!(e, UpstreamError::Unreached(_))
        }),
        (b"SSH-2.0-OpenSSH\r\n\r\n", |e| {
            matches!(e, UpstreamError::Protocol(_))
        }),
        (b"HTTP/1.1 200", |e| matches!(e, UpstreamError::Protocol(_))),
    ];
    for (answer, expected) in cases {
        let (result, _, _) = exchange(answer, None).await;
        let error = result.expect_err("a failure");
        assert!(
            expected(&error),
            "{:?}: {error}",
            String::from_utf8_lossy(answer)
        );
    }
}

#[test]
fn authorities_bracket_ipv6_and_refuse_header_injection() {
    let v6 = target(Address::V6(Ipv6Addr::LOCALHOST));
    assert_eq!(authority(&v6).expect("v6"), "[::1]:443");
    for bad in ["evil.com\r\nX-Injected: 1", "a b", "user@host", ""] {
        let error = authority(&target(Address::Domain(bad.into())));
        assert!(error.is_err(), "{bad:?}");
    }
}
