//! An HTTP CONNECT proxy with optional Basic authentication.

use std::io;
use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use crate::serve::{connect_target, listen, pipe};
use crate::{ProxyOptions, Seen, TestServer};

/// A plain HTTP proxy.
pub async fn http_proxy(options: ProxyOptions) -> TestServer {
    let options = Arc::new(options);
    listen(move |stream, seen| {
        let options = options.clone();
        async move { serve_http(stream, &options, &seen).await }
    })
    .await
}

/// Serves one CONNECT request on `client` (plain or inside TLS).
pub async fn serve_http<S>(mut client: S, options: &ProxyOptions, seen: &Seen) -> io::Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let head = read_head(&mut client).await?;
    let mut lines = head.split("\r\n");
    let request: Vec<&str> = lines.next().unwrap_or_default().split(' ').collect();
    if request.len() != 3 || request[0] != "CONNECT" {
        return answer(&mut client, "405 Method Not Allowed").await;
    }
    if let Some((user, password)) = &options.login {
        let expected = format!("Basic {}", STANDARD.encode(format!("{user}:{password}")));
        let granted = lines.any(|line| {
            line.split_once(':').is_some_and(|(name, value)| {
                name.eq_ignore_ascii_case("proxy-authorization") && value.trim() == expected
            })
        });
        if !granted {
            return answer(&mut client, "407 Proxy Authentication Required").await;
        }
    }
    let authority = request[1];
    seen.push(authority.to_string());
    let Some((host, port)) = authority.rsplit_once(':') else {
        return answer(&mut client, "400 Bad Request").await;
    };
    let host = host.trim_start_matches('[').trim_end_matches(']');
    let port: u16 = port.parse().unwrap_or(0);
    match connect_target(&options.names, host, port).await {
        Ok(target) => {
            answer(&mut client, "200 Connection established").await?;
            pipe(client, target).await;
            Ok(())
        }
        Err(_) => answer(&mut client, "502 Bad Gateway").await,
    }
}

async fn answer<S: AsyncWrite + Unpin>(client: &mut S, status: &str) -> io::Result<()> {
    let extra = if status.starts_with("407") {
        "Proxy-Authenticate: Basic realm=\"test\"\r\n"
    } else {
        ""
    };
    let text = format!("HTTP/1.1 {status}\r\n{extra}\r\n");
    client.write_all(text.as_bytes()).await?;
    client.flush().await
}

async fn read_head<S: AsyncRead + Unpin>(client: &mut S) -> io::Result<String> {
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") && head.len() < 16_384 {
        head.push(client.read_u8().await?);
    }
    String::from_utf8(head).map_err(io::Error::other)
}
