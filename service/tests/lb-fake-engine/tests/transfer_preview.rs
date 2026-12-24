//! What a transfer shows before it happens: sizes by part and by site before an export, a site left out of the file,
//! and a file of this computer recognised by its own key.

mod support;

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value, json};
use support::{Client, client, service};

const SITE: &str = "web.example.com";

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

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/profiles/shop/user-data")
}

async fn ok(calls: &mut Client, id: u64, method: &str, params: Value) -> Value {
    calls
        .send(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))
        .await;
    let answer = calls.receive_within(Duration::from_secs(60)).await;
    assert!(answer.get("result").is_some(), "{method}: {answer}");
    answer["result"].clone()
}

#[tokio::test(flavor = "multi_thread")]
async fn sizes_left_out_sites_and_files_of_this_computer() {
    let (here, server) = service("transfer-preview");
    let mut calls = client(&server, &[]).await;
    let created = ok(
        &mut calls,
        1,
        "profiles.create",
        json!({"meta": {"name": "Shop"}}),
    )
    .await;
    let id = created["profile"]["id"].as_str().expect("id").to_string();
    let profile_id = lb_profile_schema::ProfileId(id.parse().expect("uuid"));
    copy_tree(&fixture(), &here.layout.user_data(&profile_id));

    let preview = ok(
        &mut calls,
        2,
        "profiles.export_preview",
        json!({"profiles": ["Shop"]}),
    )
    .await;
    let shop = &preview["profiles"][0];
    for part in ["passport", "state", "key", "site_data", "caches"] {
        assert!(shop["parts"][part].as_u64() > Some(0), "{part}: {shop}");
    }
    assert!(shop["sites"][SITE].as_u64() > Some(0), "{shop}");

    let file = here.layout.root().join("own.lbprofile");
    let password = "correct horse battery";
    let export = json!({"profiles": ["Shop"], "to": file.to_string_lossy(), "protect": {"password": password},
                        "mode": "copy", "exclude_sites": [SITE]});
    ok(&mut calls, 3, "profiles.export", export).await;
    let read = json!({"path": file.to_string_lossy(), "password": password});
    let own = ok(&mut calls, 4, "profiles.import_preview", read).await;
    assert_eq!(own["sender"]["own"], true);
    assert_eq!(own["sender"]["known"], true);
    let warnings = own["warnings"].to_string();
    assert!(!warnings.contains("import.unknown_sender"), "{warnings}");
    assert!(own["profiles"][0]["sites"].get(SITE).is_none(), "{own}");
}
