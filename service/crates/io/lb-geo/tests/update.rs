//! The monthly database: downloaded once per month from the source, last month's edition while this month's is not
//! out, older editions removed, the newest copy on disk when downloads fail.

use std::collections::BTreeMap;
use std::io::Write;
use std::sync::{Arc, Mutex};

use flate2::Compression;
use flate2::write::GzEncoder;
use lb_geo::GeoIpDb;
use lb_geo::update::{ensure, file_name, kept};
use time::macros::date;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// A server of `files` (path → body) that records every path asked for.
async fn server(files: BTreeMap<String, Vec<u8>>) -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let base = format!("http://{}", listener.local_addr().expect("address"));
    let asked = Arc::new(Mutex::new(Vec::new()));
    let log = asked.clone();
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let mut head = Vec::new();
            while !head.ends_with(b"\r\n\r\n") {
                let Ok(byte) = stream.read_u8().await else {
                    break;
                };
                head.push(byte);
            }
            let line = String::from_utf8_lossy(&head)
                .lines()
                .next()
                .unwrap_or_default()
                .to_string();
            let target = line.split(' ').nth(1).unwrap_or_default();
            let path = target.split('?').next().unwrap_or_default().to_string();
            log.lock().expect("log").push(path.clone());
            let answer = match files.get(&path) {
                Some(body) => [
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    )
                    .into_bytes(),
                    body.clone(),
                ]
                .concat(),
                None => b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                    .to_vec(),
            };
            let _ = stream.write_all(&answer).await;
        }
    });
    (base, asked)
}

fn packed() -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder
        .write_all(include_bytes!("fixtures/city-test.mmdb"))
        .expect("pack");
    encoder.finish().expect("pack")
}

fn folder(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("lb-geo-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    path
}

#[tokio::test]
async fn the_edition_of_the_month_is_downloaded_once_and_replaces_older_ones() {
    let files = BTreeMap::from([("/dbip-city-lite-2026-12.mmdb.gz".to_string(), packed())]);
    let (base, asked) = server(files).await;
    let source = format!("{base}/dbip-city-lite-{{month}}.mmdb.gz");
    let dir = folder("monthly");
    std::fs::create_dir_all(&dir).expect("folder");
    std::fs::write(dir.join(file_name("2026-10")), b"old").expect("old edition");
    let path = ensure(&dir, &source, date!(2026 - 12 - 04))
        .await
        .expect("downloaded");
    assert_eq!(path, dir.join(file_name("2026-12")));
    GeoIpDb::open(&path).expect("a database");
    assert!(
        !dir.join(file_name("2026-10")).exists(),
        "older editions are removed"
    );
    ensure(&dir, &source, date!(2026 - 12 - 20))
        .await
        .expect("on disk");
    assert_eq!(asked.lock().expect("log").len(), 1, "no second download");
    let next = ensure(&dir, &source, date!(2027 - 01 - 02))
        .await
        .expect("last month's edition");
    assert_eq!(next, dir.join(file_name("2026-12")));
    assert_eq!(
        asked.lock().expect("log").clone(),
        [
            "/dbip-city-lite-2026-12.mmdb.gz",
            "/dbip-city-lite-2027-01.mmdb.gz"
        ]
    );
}

#[tokio::test]
async fn failed_downloads_fall_back_to_the_newest_copy_or_fail() {
    let (base, _) = server(BTreeMap::from([(
        "/bad.gz".to_string(),
        b"not gzip".to_vec(),
    )]))
    .await;
    let source = format!("{base}/dbip-city-lite-{{month}}.mmdb.gz");
    let empty = folder("empty");
    assert!(
        ensure(&empty, &source, date!(2026 - 12 - 04))
            .await
            .is_err()
    );
    let bad = format!("{base}/bad.gz?{{month}}");
    assert!(
        ensure(&empty, &bad, date!(2026 - 12 - 04)).await.is_err(),
        "not a database"
    );
    let kept = folder("kept");
    std::fs::create_dir_all(&kept).expect("folder");
    std::fs::write(kept.join(file_name("2026-08")), b"x").expect("older");
    std::fs::write(kept.join(file_name("2026-09")), b"y").expect("newer");
    let path = ensure(&kept, &source, date!(2026 - 12 - 04))
        .await
        .expect("the newest copy");
    assert_eq!(path, kept.join(file_name("2026-09")));
}

#[test]
fn the_newest_edition_on_disk_serves_meanwhile() {
    let dir = folder("meanwhile");
    assert_eq!(kept(&dir), None);
    std::fs::create_dir_all(&dir).expect("folder");
    for name in ["2026-11", "2026-12", "2025-12"] {
        std::fs::write(dir.join(file_name(name)), b"edition").expect("edition");
    }
    // One that is still being written does not count.
    std::fs::write(dir.join("dbip-city-lite-2027-01.partial"), b"part").expect("part");
    assert_eq!(kept(&dir), Some(dir.join(file_name("2026-12"))));
    let _ = std::fs::remove_dir_all(&dir);
}
