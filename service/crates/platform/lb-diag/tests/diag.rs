//! Secrets never reach logs or bundles; logs are JSON lines and rotate by size.

use std::io::{Read, Write};

use lb_diag::diag_bundle::DiagBundle;
use lb_diag::logging::json_subscriber;
use lb_diag::redact::redact;
use lb_diag::rotating_file::RotatingFile;
use lb_diag::secret::{Secret, presence};

const VALUE: &str = "hunter2-profile-key";

fn scratch_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("lb-diag-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir
}

#[test]
fn a_secret_prints_as_a_placeholder() {
    let secret = Secret::new(VALUE.to_string());
    assert_eq!(format!("{secret:?}"), "Secret(..)");
    assert_eq!(format!("{:?}", Some(&secret)), "Some(Secret(..))");
    assert_eq!(presence(Some(&secret)), "set");
    assert_eq!(presence::<String>(None), "unset");
    assert_eq!(secret.expose(), VALUE);
}

#[test]
fn logs_are_json_lines_without_secrets() {
    let dir = scratch_dir("logs");
    let subscriber = json_subscriber(&dir, "lbd", "info").expect("subscriber");
    tracing::subscriber::with_default(subscriber, || {
        let span = tracing::info_span!("request", profile_id = "ef5c6bef", request_id = "start-1");
        let _entered = span.enter();
        let key = Secret::new(VALUE.to_string());
        tracing::info!(key = ?key, "profile started");
    });
    let text = std::fs::read_to_string(dir.join("lbd.log")).expect("log file");
    assert!(!text.contains(VALUE), "{text}");
    let line: serde_json::Value =
        serde_json::from_str(text.lines().next().expect("a line")).expect("JSON");
    assert_eq!(line["message"], "profile started");
    assert_eq!(line["level"], "INFO");
    assert_eq!(line["span"]["profile_id"], "ef5c6bef");
    assert_eq!(line["key"], "Secret(..)");
}

#[test]
fn files_rotate_by_size_and_keep_a_limit() {
    let dir = scratch_dir("rotate");
    let mut file = RotatingFile::open(&dir, "lbd", 100, 3).expect("open");
    for _ in 0..20 {
        file.write_all(&[b'x'; 40]).expect("write");
    }
    file.flush().expect("flush");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .expect("dir")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names, ["lbd.1.log", "lbd.2.log", "lbd.log"]);
    for name in names {
        assert!(std::fs::metadata(dir.join(name)).expect("meta").len() <= 100);
    }
}

#[test]
fn bundles_are_redacted() {
    let dir = scratch_dir("bundle");
    std::fs::write(
        dir.join("lbd.log"),
        "{\"proxy\":\"socks5://ann:s3cr3t@203.0.113.5:1080\"}\n",
    )
    .expect("log");
    let path = dir.join("bundle.zip");
    let mut bundle = DiagBundle::create(&path).expect("create");
    assert_eq!(bundle.add_logs(&dir).expect("logs"), 1);
    bundle
        .add_text(
            "settings.json",
            "{\"remote_access\": {\"token\": \"abc123\"}, \"port\": 50817}",
        )
        .expect("text");
    bundle.finish().expect("finish");
    let mut archive =
        zip::ZipArchive::new(std::fs::File::open(&path).expect("zip")).expect("archive");
    let mut all = String::new();
    for index in 0..archive.len() {
        archive
            .by_index(index)
            .expect("entry")
            .read_to_string(&mut all)
            .expect("read");
    }
    assert!(!all.contains("s3cr3t") && !all.contains("abc123"), "{all}");
    assert!(
        all.contains("socks5://ann:***@203.0.113.5:1080") && all.contains("50817"),
        "{all}"
    );
}

#[test]
fn redaction_handles_headers_and_query_strings() {
    assert_eq!(redact("Authorization: Bearer xyz"), "Authorization: ***");
    assert_eq!(redact("GET /cb?token=abc&x=1"), "GET /cb?token=***&x=1");
    assert_eq!(redact("nothing secret here"), "nothing secret here");
}
