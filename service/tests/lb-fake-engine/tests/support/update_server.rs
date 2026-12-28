//! A test release channel: a tiny HTTP/1.1 server on loopback serving the files of a folder. A file with a neighbour
//! `<name>.stalled` comes halfway and stays there until the neighbour is gone; `<name>.paced` holds the bytes a second it
//! comes at.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// A running test channel.
pub struct UpdateServer {
    /// `http://127.0.0.1:<port>/`.
    pub base: String,
    /// The served folder.
    pub folder: PathBuf,
    /// Requests answered.
    pub requests: Arc<AtomicUsize>,
}

impl UpdateServer {
    /// Serves `folder` until the runtime ends.
    pub async fn start(folder: PathBuf) -> UpdateServer {
        std::fs::create_dir_all(&folder).expect("folder");
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let base = format!("http://{}/", listener.local_addr().expect("address"));
        let requests = Arc::new(AtomicUsize::new(0));
        let (served, counter) = (folder.clone(), requests.clone());
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                counter.fetch_add(1, Ordering::Relaxed);
                tokio::spawn(answer(stream, served.clone()));
            }
        });
        UpdateServer {
            base,
            folder,
            requests,
        }
    }

    /// The URL of the list of releases.
    pub fn channel_url(&self) -> String {
        format!("{}updates.json", self.base)
    }
}

/// The path a request asks for, without its first slash.
async fn asked(stream: &mut tokio::net::TcpStream) -> Option<String> {
    let mut head = Vec::new();
    let mut byte = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") && head.len() < 8192 {
        if stream.read(&mut byte).await.unwrap_or(0) == 0 {
            return None;
        }
        head.push(byte[0]);
    }
    let text = String::from_utf8_lossy(&head);
    let path = text.split_whitespace().nth(1).unwrap_or("/");
    Some(path.trim_start_matches('/').to_string())
}

async fn answer(mut stream: tokio::net::TcpStream, folder: PathBuf) {
    let Some(path) = asked(&mut stream).await else {
        return;
    };
    let file = (!path.contains(".."))
        .then(|| folder.join(&path))
        .and_then(|f| std::fs::read(f).ok());
    let response = match file {
        Some(body) => {
            let mut bytes = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            )
            .into_bytes();
            let stalled = folder.join(format!("{path}.stalled"));
            if let Some(pace) = pace(&folder, &path) {
                let _ = stream.write_all(&bytes).await;
                return paced(stream, &body, pace, &stalled).await;
            }
            if stalled.exists() {
                let (first, rest) = body.split_at(body.len() / 2);
                bytes.extend_from_slice(first);
                let _ = stream.write_all(&bytes).await;
                while stalled.exists() {
                    tokio::time::sleep(std::time::Duration::from_millis(20)).await;
                }
                rest.to_vec()
            } else {
                bytes.extend_from_slice(&body);
                bytes
            }
        }
        None => {
            b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec()
        }
    };
    let _ = stream.write_all(&response).await;
    let _ = stream.shutdown().await;
}

fn pace(folder: &std::path::Path, path: &str) -> Option<usize> {
    let pace = std::fs::read_to_string(folder.join(format!("{path}.paced"))).ok()?;
    pace.trim().parse().ok()
}

/// Sends the body at `pace` bytes a second; it rests while `stalled` is there.
async fn paced(
    mut stream: tokio::net::TcpStream,
    body: &[u8],
    pace: usize,
    stalled: &std::path::Path,
) {
    const PARTS: usize = 20;
    for part in body.chunks((pace / PARTS).max(1)) {
        while stalled.exists() {
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        if stream.write_all(part).await.is_err() {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_secs(1) / PARTS as u32).await;
    }
    let _ = stream.shutdown().await;
}
