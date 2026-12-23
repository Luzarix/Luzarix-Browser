//! A loopback update server for tests: an update check gets the component its request names (or `noupdate` when the
//! request already has that version), and a GET of `/<app id>.crx3` gets that component's package.

use std::sync::Arc;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// A component the server offers.
#[derive(Debug, Clone, Default)]
pub(crate) struct Served {
    pub(crate) app_id: String,
    pub(crate) version: String,
    pub(crate) package: Vec<u8>,
    /// Another SHA-256 than the package's (a tampered package).
    pub(crate) hash: Option<String>,
    /// Another download address than the server's own.
    pub(crate) codebase: Option<String>,
}

fn answer(served: &[Served], base: &str, body: &[u8]) -> Vec<u8> {
    let request: Value = serde_json::from_slice(body).unwrap_or_default();
    let app = &request["request"]["app"][0];
    let found = served.iter().find(|s| app["appid"] == s.app_id.as_str());
    let check = match found {
        None => json!({"status": "error-unknownApplication"}),
        Some(s) if app["version"] == s.version.as_str() => json!({"status": "noupdate"}),
        Some(s) => {
            let hash = s
                .hash
                .clone()
                .unwrap_or_else(|| crate::download::hex(&Sha256::digest(&s.package)));
            let codebase = s.codebase.clone().unwrap_or_else(|| base.to_string());
            json!({"status": "ok", "urls": {"url": [{"codebase": codebase}]}, "manifest": {"version": s.version,
                "packages": {"package": [{"name": format!("{}.crx3", s.app_id), "hash_sha256": hash}]}}})
        }
    };
    format!(
        ")]}}'\n{}",
        json!({"response": {"app": [{"updatecheck": check}]}})
    )
    .into_bytes()
}

fn package(served: &[Served], head: &str) -> Vec<u8> {
    let path = head.split_whitespace().nth(1).unwrap_or_default();
    served
        .iter()
        .find(|s| path == format!("/{}.crx3", s.app_id))
        .map(|s| s.package.clone())
        .unwrap_or_default()
}

/// A CRX3 package whose `manifest.json` names `version`, with `files` beside it.
pub(crate) fn package_with(version: &str, files: &[(&str, &[u8])]) -> Vec<u8> {
    use std::io::Write;
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file("manifest.json", options).expect("entry");
    zip.write_all(json!({ "version": version }).to_string().as_bytes())
        .expect("manifest");
    for (name, bytes) in files {
        zip.start_file(*name, options).expect("entry");
        zip.write_all(bytes).expect("file");
    }
    super::crx::package_of(&zip.finish().expect("zip").into_inner())
}

/// Starts the server; returns its base address (`http://127.0.0.1:<port>/`).
pub(crate) async fn update_server(served: Vec<Served>) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let base = format!("http://{}/", listener.local_addr().expect("address"));
    let served = Arc::new(served);
    let own = base.clone();
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let mut head = Vec::new();
            let mut byte = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") && stream.read(&mut byte).await.unwrap_or(0) == 1 {
                head.push(byte[0]);
            }
            let text = String::from_utf8_lossy(&head).into_owned();
            let length = text
                .to_ascii_lowercase()
                .lines()
                .find_map(|line| line.strip_prefix("content-length:").map(str::to_string))
                .and_then(|value| value.trim().parse::<usize>().ok())
                .unwrap_or(0);
            let mut body = vec![0u8; length];
            let _ = stream.read_exact(&mut body).await;
            let reply = if text.starts_with("POST") {
                answer(&served, &own, &body)
            } else {
                package(&served, &text)
            };
            let mut response = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                reply.len()
            )
            .into_bytes();
            response.extend_from_slice(&reply);
            let _ = stream.write_all(&response).await;
        }
    });
    base
}
