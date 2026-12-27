//! A DNS-over-HTTPS test server: RFC 8484 `POST /dns-query` over HTTP/2 or HTTP/1.1 and TLS (the test identity). It
//! answers A and AAAA questions from a table (unknown names get "no such name", names of `silent.test` no answer ever)
//! and records every question as `<name> A`, `<name> AAAA` or `<name> HTTPS`.

use std::collections::BTreeMap;
use std::convert::Infallible;
use std::io;
use std::net::IpAddr;
use std::sync::Arc;

use http_body_util::{BodyExt, Full};
use hyper::body::{Bytes, Incoming};
use hyper::service::service_fn;
use hyper::{Request, Response, StatusCode};
use hyper_util::rt::{TokioExecutor, TokioIo};
use hyper_util::server::conn::auto;

use crate::https::acceptor;
use crate::serve::listen;
use crate::{Seen, TestServer};

type Table = BTreeMap<String, Vec<IpAddr>>;

/// Names nobody answers for: the servers of such a domain are down, and the resolver goes on waiting for them.
const SILENT: &str = "silent.test";

/// A DoH server answering from `table`.
pub async fn doh_server(table: Table) -> TestServer {
    let table = Arc::new(table);
    let acceptor = acceptor(&["h2", "http/1.1"]);
    listen(move |stream, seen| {
        let (table, acceptor) = (table.clone(), acceptor.clone());
        async move {
            let client = acceptor.accept(stream).await?;
            let service = service_fn(move |request| {
                let (table, seen) = (table.clone(), seen.clone());
                async move { answered(request, &table, &seen).await }
            });
            auto::Builder::new(TokioExecutor::new())
                .serve_connection(TokioIo::new(client), service)
                .await
                .map_err(io::Error::other)
        }
    })
    .await
}

async fn answered(
    request: Request<Incoming>,
    table: &Table,
    seen: &Seen,
) -> Result<Response<Full<Bytes>>, Infallible> {
    let query = request.into_body().collect().await;
    let query = query.map(|query| query.to_bytes()).unwrap_or_default();
    let asked = question(&query).ok();
    if let Some((name, kind, _)) = &asked {
        seen.push(format!("{name} {}", type_name(*kind)));
        if name.ends_with(SILENT) {
            std::future::pending::<()>().await;
        }
    }
    let answer = asked.map(|(name, kind, end)| {
        let found = table.get(&name.to_ascii_lowercase());
        respond(&query[..end], kind, found.map(Vec::as_slice))
    });
    let (status, body) = match answer {
        Some(answer) => (StatusCode::OK, answer),
        None => (StatusCode::BAD_REQUEST, Vec::new()),
    };
    let mut response = Response::new(Full::new(Bytes::from(body)));
    *response.status_mut() = status;
    Ok(response)
}

fn type_name(kind: u16) -> String {
    match kind {
        1 => "A".into(),
        28 => "AAAA".into(),
        65 => "HTTPS".into(),
        other => format!("TYPE{other}"),
    }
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
