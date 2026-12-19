//! The store on made-up packages, a whole refresh against a loopback update server, and (ignored) Google's server.

use std::io::Write;

use tokio::io::{AsyncReadExt, AsyncWriteExt};

use super::*;

fn scratch(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("lb-widevine-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    folder
}

/// A CRX3 package of a CDM whose manifest names `version`.
fn package(version: &str) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file("manifest.json", options).expect("entry");
    zip.write_all(format!("{{\"version\": \"{version}\"}}").as_bytes())
        .expect("manifest");
    zip.start_file("_platform_specific/win_x64/widevinecdm.dll", options)
        .expect("entry");
    zip.write_all(b"dll").expect("library");
    crx::package_of(&zip.finish().expect("zip").into_inner())
}

#[test]
fn a_package_is_installed_and_replaces_the_older_one() {
    let root = scratch("install");
    let store = WidevineStore::new(&root);
    assert!(store.installed().is_none());
    assert!(store.due(Duration::from_secs(3600)));
    store
        .install("4.10.3000.0", &package("4.10.3000.0"))
        .expect("installed");
    let newer = store
        .install("4.10.3112.0", &package("4.10.3112.0"))
        .expect("installed");
    assert_eq!(store.installed(), Some(newer));
    assert!(!root.join("4.10.3000.0").exists());
    assert!(
        store
            .install("4.10.4000.0", &package("4.10.9999.0"))
            .is_err()
    );
    assert!(store.install("..", &package("..")).is_err());
    assert!(store.due(Duration::from_secs(3600)), "never checked");
    store.mark_checked();
    assert!(!store.due(Duration::from_secs(3600)));
    let _ = std::fs::remove_dir_all(&root);
}

/// Answers one update check with `answer` and every other request with `package`.
async fn update_server(answer: String, package: Vec<u8>) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let base = format!("http://{}/", listener.local_addr().expect("address"));
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let mut head = Vec::new();
            let mut byte = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") && stream.read(&mut byte).await.unwrap_or(0) == 1 {
                head.push(byte[0]);
            }
            let text = String::from_utf8_lossy(&head).to_ascii_lowercase();
            let length = text
                .lines()
                .find_map(|line| line.strip_prefix("content-length:"))
                .and_then(|value| value.trim().parse::<usize>().ok())
                .unwrap_or(0);
            let mut body = vec![0u8; length];
            let _ = stream.read_exact(&mut body).await;
            let reply = if text.starts_with("post") {
                answer.clone().into_bytes()
            } else {
                package.clone()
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

fn requester() -> Requester {
    Requester {
        chrome_version: "159.0.8154.58".into(),
        os_build: Some("26200".into()),
    }
}

#[tokio::test]
async fn a_refresh_fetches_checks_and_installs() {
    let root = scratch("refresh");
    let store = WidevineStore::new(&root);
    let bytes = package("4.10.3112.0");
    let hash = crate::download::hex(&Sha256::digest(&bytes));
    let answer = |base: &str, hash: &str| {
        format!(
            ")]}}'\n{{\"response\": {{\"app\": [{{\"updatecheck\": {{\"status\": \"ok\", \"urls\": {{\"url\": \
             [{{\"codebase\": \"{base}\"}}]}}, \"manifest\": {{\"version\": \"4.10.3112.0\", \"packages\": \
             {{\"package\": [{{\"name\": \"cdm.crx3\", \"hash_sha256\": \"{hash}\"}}]}}}}}}}}]}}}}"
        )
    };
    let wrong = update_server(
        answer("http://127.0.0.1:9/", &"0".repeat(64)),
        bytes.clone(),
    )
    .await;
    let base = update_server(String::new(), bytes.clone()).await;
    let refused = store
        .refresh(&wrong, &requester())
        .await
        .err()
        .map(|e| e.problem);
    assert_eq!(
        refused,
        Some(UpdateProblem::Network),
        "the package address is closed"
    );
    let good = update_server(answer(&base, &hash), bytes.clone()).await;
    let fresh = store.refresh(&good, &requester()).await.expect("refreshed");
    assert_eq!(fresh.as_deref(), Some("4.10.3112.0"));
    assert!(!store.due(Duration::from_secs(3600)));
    let tampered = update_server(answer(&base, &"0".repeat(64)), bytes).await;
    store.remove_others(None);
    let refused = store
        .refresh(&tampered, &requester())
        .await
        .err()
        .map(|e| e.problem);
    assert_eq!(refused, Some(UpdateProblem::Hash));
    let _ = std::fs::remove_dir_all(&root);
}

/// Google's server: `cargo test -p lb-engine-store widevine -- --ignored`.
#[tokio::test]
#[ignore = "downloads the CDM from Google"]
async fn google_serves_the_cdm() {
    let root = scratch("google");
    let store = WidevineStore::new(&root);
    let version = store
        .refresh(UPDATE_URL, &requester())
        .await
        .expect("a CDM");
    let installed = store.installed().expect("installed");
    assert_eq!(version.as_deref(), Some(installed.version.as_str()));
    assert!(installed.folder.join("manifest.json").is_file());
    assert_eq!(
        store.refresh(UPDATE_URL, &requester()).await.ok(),
        Some(None)
    );
    let _ = std::fs::remove_dir_all(&root);
}
