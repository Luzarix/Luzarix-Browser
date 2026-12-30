//! A "what is my IP" test service: answers every HTTP request with a fixed text (plain, or over TLS with the test
//! identity on Windows).

use std::io;
use std::sync::Arc;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use crate::TestServer;
use crate::serve::listen;

pub(crate) async fn answer<S: AsyncRead + AsyncWrite + Unpin>(
    client: &mut S,
    text: &str,
) -> io::Result<()> {
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        head.push(client.read_u8().await?);
    }
    let reply =
        format!("HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nConnection: close\r\n\r\n{text}\n");
    client.write_all(reply.as_bytes()).await?;
    client.shutdown().await
}

/// A plain HTTP service answering `text`.
pub async fn ip_echo(text: &str) -> TestServer {
    let text: Arc<str> = text.into();
    listen(move |mut stream, seen| {
        let text = text.clone();
        async move {
            seen.push("asked".into());
            answer(&mut stream, &text).await
        }
    })
    .await
}

/// A plain HTTP service that answers `first` once and `then` from then on: a proxy whose exit moves.
pub async fn moving_ip_echo(first: &str, then: &str) -> TestServer {
    let texts: [Arc<str>; 2] = [first.into(), then.into()];
    listen(move |mut stream, seen| {
        seen.push("asked".into());
        let text = texts[usize::from(seen.all().len() > 1)].clone();
        async move { answer(&mut stream, &text).await }
    })
    .await
}

/// An HTTPS service answering `text`.
#[cfg(windows)]
pub async fn https_ip_echo(text: &str) -> TestServer {
    let text: Arc<str> = text.into();
    let acceptor = crate::https::acceptor(&[]);
    listen(move |stream, seen| {
        let (text, acceptor) = (text.clone(), acceptor.clone());
        async move {
            seen.push("asked".into());
            let mut client = acceptor.accept(stream).await?;
            answer(&mut client, &text).await
        }
    })
    .await
}
