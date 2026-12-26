//! One GET through a route: how the services that tell something about an exit are asked.

use std::net::IpAddr;

use lb_socks::{Address, Destination};
use lb_upstream::Upstream;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio_native_tls::TlsConnector;

/// The largest answer read.
const LARGEST_ANSWER: u64 = 32 * 1024;

/// The body of a `200` answer of `url`, or `None`.
pub(crate) async fn get(upstream: &dyn Upstream, tls: &TlsConnector, url: &str) -> Option<String> {
    let url = reqwest::Url::parse(url).ok()?;
    let named = url.host_str()?;
    let host = named
        .trim_start_matches('[')
        .trim_end_matches(']')
        .to_string();
    let address = match host.parse::<IpAddr>() {
        Ok(IpAddr::V4(ip)) => Address::V4(ip),
        Ok(IpAddr::V6(ip)) => Address::V6(ip),
        Err(_) => Address::Domain(host.clone()),
    };
    let port = url.port_or_known_default()?;
    let path = match url.query() {
        Some(query) => format!("{}?{query}", url.path()),
        None => url.path().to_string(),
    };
    let request = format!(
        "GET {path} HTTP/1.0\r\nHost: {named}\r\nUser-Agent: curl/8.11.0\r\nAccept: */*\r\n\r\n"
    );
    let mut tunnel = upstream
        .connect(&Destination { address, port })
        .await
        .ok()?;
    let answer = match url.scheme() {
        "https" => {
            let mut secure = tls.connect(&host, tunnel).await.ok()?;
            exchange(&mut secure, &request).await?
        }
        "http" => exchange(&mut tunnel, &request).await?,
        _ => return None,
    };
    body(&answer)
}

async fn exchange<S: AsyncRead + AsyncWrite + Unpin>(
    stream: &mut S,
    request: &str,
) -> Option<Vec<u8>> {
    stream.write_all(request.as_bytes()).await.ok()?;
    let mut answer = Vec::new();
    stream
        .take(LARGEST_ANSWER)
        .read_to_end(&mut answer)
        .await
        .ok()?;
    Some(answer)
}

fn body(answer: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(answer).ok()?;
    let (head, body) = text.split_once("\r\n\r\n")?;
    let status = head.lines().next()?.split(' ').nth(1)?;
    (status == "200").then(|| body.to_string())
}
