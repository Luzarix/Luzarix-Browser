//! A sender's profile built from `service/tests/fixtures/profiles/shop` plus SQLite databases with free pages.

#![allow(dead_code, unreachable_pub)]

use std::path::{Path, PathBuf};

use lb_api::methods::profiles::export::{ExportInclude, TransferMode};
use lb_diag::Secret;
use lb_formats::transfer_manifest::TransferSender;
use lb_profile_schema::ProfileId;
use lb_profile_schema::profile::ProfileName;
use lb_transfer::TransferIdentity;
use lb_transfer::crypto::encryption::Protect;
use lb_transfer::export::{ExportRequest, ProfileSource};

/// The id of the fixture profile (`docs/reference/examples/profile-windows11-desktop.json`).
pub const PROFILE_ID: &str = "ef5c6bef-9be9-4a36-9a1d-515c8856ac5e";

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..")
}

/// A fresh folder for a test.
pub fn scratch(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("lb-transfer-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("scratch");
    root
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("folder");
    for entry in std::fs::read_dir(from)
        .expect("fixture")
        .filter_map(Result::ok)
    {
        let target = to.join(entry.file_name());
        if entry.file_type().expect("type").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).expect("copy");
        }
    }
}

/// A SQLite database with `rows` rows, `deleted` of them deleted again (free pages).
pub fn database(path: &Path, rows: usize, deleted: usize) {
    // The fixture folder holds no `Network` folder: Git does not keep an empty one, and a clean checkout lacks it.
    std::fs::create_dir_all(path.parent().expect("a folder")).expect("folder");
    let connection = rusqlite::Connection::open(path).expect("sqlite");
    connection
        .execute_batch(
            "PRAGMA journal_mode=DELETE; CREATE TABLE cookies (host TEXT, name TEXT, value BLOB);",
        )
        .expect("schema");
    for row in 0..rows {
        let value = vec![u8::try_from(row % 251).unwrap_or(0); 512];
        connection
            .execute(
                "INSERT INTO cookies VALUES (?1, ?2, ?3)",
                rusqlite::params![format!("h{row}.example"), "sid", value],
            )
            .expect("insert");
    }
    connection
        .execute("DELETE FROM cookies WHERE rowid <= ?1", [deleted as i64])
        .expect("delete");
}

/// Every row of a database's `cookies` table.
pub fn rows(path: &Path) -> Vec<(String, String, Vec<u8>)> {
    let connection = rusqlite::Connection::open(path).expect("sqlite");
    let mut query = connection
        .prepare("SELECT host, name, value FROM cookies ORDER BY rowid")
        .expect("query");
    query
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .expect("rows")
        .map(|r| r.expect("row"))
        .collect()
}

/// The sender's profile folder (`<root>/user-data`) and its source for an export.
pub fn sender_profile(root: &Path) -> ProfileSource {
    let user_data = root.join("user-data");
    copy_tree(
        &repo().join("service/tests/fixtures/profiles/shop/user-data"),
        &user_data,
    );
    database(&user_data.join("Default/Network/Cookies"), 200, 150);
    database(&user_data.join("Default/Login Data"), 10, 0);
    let examples = repo().join("docs/reference/examples");
    ProfileSource {
        id: ProfileId(PROFILE_ID.parse().expect("uuid")),
        name: ProfileName("Shop-EU-014".into()),
        revision: 14,
        highest_engine: None,
        profile_json: std::fs::read(examples.join("profile-windows11-desktop.json"))
            .expect("profile"),
        state_json: std::fs::read(examples.join("profile-state-windows11-desktop.json"))
            .expect("state"),
        key: Secret::new([42; 32]),
        proxy_json: Some(Secret::new(
            br#"{"host":"proxy.example","port":1080,"password":"p4ss"}"#.to_vec(),
        )),
        gpu_set_json: Some(br#"{"id":"this-computer/a-card-00c0ffee"}"#.to_vec()),
        user_data,
        digest: None,
    }
}

/// An export request to `to`.
pub fn request(to: &Path, protect: Protect, scratch: &Path) -> ExportRequest {
    ExportRequest {
        to: to.to_path_buf(),
        include: ExportInclude::default(),
        protect,
        mode: TransferMode::Move,
        exclude_sites: vec!["mail.example.org".into()],
        sender: TransferSender {
            name: Some("Sender".into()),
            service: "0.1.0".into(),
        },
        scratch: scratch.to_path_buf(),
    }
}

/// A fixed identity.
pub fn identity(seed: u8) -> TransferIdentity {
    TransferIdentity::from_seed(Secret::new([seed; 32]))
}
