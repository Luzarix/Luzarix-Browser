//! HTTP proxies: `CONNECT host:port`, over plain TCP (`http`) or inside TLS to the proxy (`https`), with Basic
//! authentication. The target's name travels in the request; nothing is resolved here.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use lb_socks::{Address, Destination};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio_native_tls::TlsConnector;

use crate::endpoint::{Credentials, Endpoint};
use crate::error::{UpstreamError, UpstreamResult};
use crate::timeouts::within;
use crate::{Associating, Connecting, Tunnel, Upstream};

/// The longest response head accepted.
const HEAD_LIMIT: usize = 16 * 1024;

/// An HTTP or HTTPS proxy.
#[derive(Debug)]
pub struct HttpConnect {
    endpoint: Endpoint,
    tls: Option<TlsConnector>,
}

impl HttpConnect {
    /// A proxy at `endpoint`; with `tls`, the connection to the proxy is TLS (an `https` proxy).
    pub fn new(endpoint: Endpoint, tls: Option<TlsConnector>) -> HttpConnect {
        HttpConnect { endpoint, tls }
    }

    async fn tunnel(&self, target: &Destination) -> UpstreamResult<Tunnel> {
        let tcp = self.endpoint.dial().await?;
        let credentials = self.endpoint.credentials.as_ref();
        within(self.endpoint.timeouts.handshake, "proxy handshake", async {
            match &self.tls {
                Some(tls) => {
                    let mut stream = tls
                        .connect(&self.endpoint.host, tcp)
                        .await
                        .map_err(|e| UpstreamError::Tls(e.to_string()))?;
                    handshake(&mut stream, target, credentials).await?;
                    Ok(Box::new(stream) as Tunnel)
                }
                None => {
                    let mut stream = tcp;
                    handshake(&mut stream, target, credentials).await?;
                    Ok(Box::new(stream) as Tunnel)
                }
            }
        })
        .await
    }
}

impl Upstream for HttpConnect {
    fn connect<'a>(&'a self, target: &'a Destination) -> Connecting<'a> {
        Box::pin(self.tunnel(target))
    }

    fn associate(&self) -> Associating<'_> {
        Box::pin(async { Err(UpstreamError::UdpUnsupported) })
    }

    fn carries_udp(&self) -> bool {
        false
    }
}

/// `host:port` of a target as a CONNECT request names it (IPv6 in brackets).
pub fn authority(target: &Destination) -> UpstreamResult<String> {
    Ok(match &target.address {
        Address::V4(ip) => format!("{ip}:{}", target.port),
        Address::V6(ip) => format!("[{ip}]:{}", target.port),
        Address::Domain(name) => {
            let plain = !name.is_empty()
                && name
                    .bytes()
                    .all(|b| b.is_ascii_graphic() && !b"/@[]".contains(&b));
            if !plain {
                return Err(UpstreamError::Refused(format!("not a host name: {name:?}")));
            }
            format!("{name}:{}", target.port)
        }
    })
}

/// Sends the CONNECT request and reads the answer; on success the stream is the tunnel.
pub async fn handshake<S>(
    stream: &mut S,
    target: &Destination,
    credentials: Option<&Credentials>,
) -> UpstreamResult<()>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let authority = authority(target)?;
    let mut request = format!("CONNECT {authority} HTTP/1.1\r\nHost: {authority}\r\n");
    if let Some(login) = credentials {
        let token = STANDARD.encode(format!("{}:{}", login.username, login.password));
        request.push_str(&format!("Proxy-Authorization: Basic {token}\r\n"));
    }
    request.push_str("\r\n");
    stream.write_all(request.as_bytes()).await?;
    stream.flush().await?;
    let head = read_head(stream).await?;
    status(&head, credentials.is_some())
}

/// The response head, read byte by byte so that no tunnel data is consumed.
async fn read_head<S: AsyncRead + Unpin>(stream: &mut S) -> UpstreamResult<String> {
    let mut head = Vec::with_capacity(128);
    while !head.ends_with(b"\r\n\r\n") {
        if head.len() >= HEAD_LIMIT {
            return Err(UpstreamError::Protocol("response head too long".into()));
        }
        head.push(stream.read_u8().await?);
    }
    String::from_utf8(head).map_err(|_| UpstreamError::Protocol("response head is not text".into()))
}

/// Success for `2xx`; 407 is an authentication failure, anything else a refusal.
fn status(head: &str, sent_credentials: bool) -> UpstreamResult<()> {
    let line = head.lines().next().unwrap_or_default();
    let mut parts = line.splitn(3, ' ');
    let version = parts.next().unwrap_or_default();
    let code: u16 = parts
        .next()
        .and_then(|c| c.parse().ok())
        .filter(|_| version.starts_with("HTTP/1."))
        .ok_or_else(|| UpstreamError::Protocol(format!("not an HTTP status line: {line:?}")))?;
    let reason = parts.next().unwrap_or_default().trim();
    match code {
        200..=299 => Ok(()),
        407 if sent_credentials => Err(UpstreamError::Auth("wrong user name or password".into())),
        407 => Err(UpstreamError::Auth(
            "the proxy wants a user name and password".into(),
        )),
        502..=504 => Err(UpstreamError::Unreached(format!("HTTP {code} {reason}"))),
        _ => Err(UpstreamError::Refused(format!("HTTP {code} {reason}"))),
    }
}
