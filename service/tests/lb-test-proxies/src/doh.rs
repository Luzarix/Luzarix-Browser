//! A DNS-over-HTTPS test server: RFC 8484 `POST /dns-query` over HTTP/1.1 and TLS (the test identity). It answers
//! A and AAAA questions from a table (unknown names get "no such name") and records every question as
//! `<name> A`, `<name> AAAA` or `<name> HTTPS`.

use std::collections::BTreeMap;
use std::io;
use std::net::IpAddr;
use std::sync::Arc;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use crate::TestServer;
use crate::https::acceptor;
use crate::serve::listen;

/// A DoH server answering from `table`.
pub async fn doh_server(table: BTreeMap<String, Vec<IpAddr>>) -> TestServer {
    let table = Arc::new(table);
    let acceptor = acceptor();
    listen(move |stream, seen| {
        let (table, acceptor) = (table.clone(), acceptor.clone());
        async move {
            let mut client = acceptor.accept(stream).await?;
            while let Some((query, last)) = read_request(&mut client).await? {
                let (name, kind, end) = question(&query)?;
                seen.push(format!("{name} {}", type_name(kind)));
                let found = table.get(&name.to_ascii_lowercase()).cloned();
                let answer = respond(&query[..end], kind, found.as_deref());
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/dns-message\r\nContent-Length: {}\r\n\r\n",
                    answer.len()
                );
                client.write_all(head.as_bytes()).await?;
                client.write_all(&answer).await?;
                client.flush().await?;
                if last {
                    break;
                }
            }
            client.shutdown().await
        }
    })
    .await
}

fn type_name(kind: u16) -> String {
    match kind {
        1 => "A".into(),
        28 => "AAAA".into(),
        65 => "HTTPS".into(),
        other => format!("TYPE{other}"),
    }
}

/// The body of the next request and whether the client wants no other on this connection, or `None` when it closed it.
async fn read_request<S: AsyncRead + AsyncWrite + Unpin>(
    client: &mut S,
) -> io::Result<Option<(Vec<u8>, bool)>> {
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        match client.read_u8().await {
            Ok(byte) => head.push(byte),
            Err(e) if e.kind() == io::ErrorKind::UnexpectedEof && head.is_empty() => {
                return Ok(None);
            }
            Err(e) => return Err(e),
        }
    }
    let head = String::from_utf8_lossy(&head).to_ascii_lowercase();
    let length: usize = head
        .lines()
        .find_map(|line| line.strip_prefix("content-length:"))
        .and_then(|value| value.trim().parse().ok())
        .ok_or_else(|| io::Error::other("no content-length"))?;
    let mut body = vec![0u8; length];
    client.read_exact(&mut body).await?;
    Ok(Some((body, head.contains("connection: close"))))
}

/// The question's name, type and the offset where it ends.
fn question(query: &[u8]) -> io::Result<(String, u16, usize)> {
    let malformed = || io::Error::other("malformed query");
    let mut at = 12;
    let mut labels = Vec::new();
    loop {
        let length = usize::from(*query.get(at).ok_or_else(malformed)?);
        if length == 0 {
            break;
        }
        let label = query.get(at + 1..at + 1 + length).ok_or_else(malformed)?;
        labels.push(String::from_utf8_lossy(label).into_owned());
        at += 1 + length;
    }
    let kind = query.get(at + 1..at + 3).ok_or_else(malformed)?;
    Ok((
        labels.join("."),
        u16::from_be_bytes([kind[0], kind[1]]),
        at + 5,
    ))
}

/// An answer to `query` (its header and question) with the addresses of type `kind`.
fn respond(query: &[u8], kind: u16, found: Option<&[IpAddr]>) -> Vec<u8> {
    let records: Vec<Vec<u8>> = found
        .unwrap_or_default()
        .iter()
        .filter_map(|ip| match (ip, kind) {
            (IpAddr::V4(v4), 1) => Some(v4.octets().to_vec()),
            (IpAddr::V6(v6), 28) => Some(v6.octets().to_vec()),
            _ => None,
        })
        .collect();
    let mut out = query.to_vec();
    out[2] = 0x81;
    out[3] = if found.is_some() { 0x80 } else { 0x83 };
    out[6..8].copy_from_slice(&(records.len() as u16).to_be_bytes());
    // The question alone is repeated: none of the query's additional records (EDNS) follow.
    out[8..12].fill(0);
    for data in records {
        out.extend_from_slice(&[0xC0, 0x0C]);
        out.extend_from_slice(&kind.to_be_bytes());
        out.extend_from_slice(&[0, 1, 0, 0, 0, 60]);
        out.extend_from_slice(&(data.len() as u16).to_be_bytes());
        out.extend_from_slice(&data);
    }
    out
}
