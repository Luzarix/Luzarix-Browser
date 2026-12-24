//! Extensions in a transfer file: the recipient gets them switched off, unless the import confirms them.

mod support;

use std::path::Path;

use serde_json::{Value, json};
use support::contract::checked;
use support::{Client, client, service};

async fn extension_of(calls: &mut Client, profile: &str) -> Value {
    let list = json!({"profile": profile});
    let all = checked(calls, 9, "extensions.list", list, None).await;
    all["result"]["extensions"][0].clone()
}

async fn import(calls: &mut Client, file: &Path, enable: bool) -> String {
    let import = json!({"path": file.to_string_lossy(), "password": "a long password",
        "on_conflict": "copy", "enable_extensions": enable});
    let done = checked(calls, 8, "profiles.import", import, None).await;
    let id = done["result"]["profiles"][0]["id"].as_str();
    id.expect("an id").to_string()
}

#[tokio::test(flavor = "multi_thread")]
async fn extensions_of_an_import_wait_for_the_recipient() {
    let (sender, sender_server) = service("extension-transfer-from");
    let (_recipient, recipient_server) = service("extension-transfer-to");
    let mut calls = client(&sender_server, &[]).await;
    let mut there = client(&recipient_server, &[]).await;
    let folder = sender.layout.root().join("notes");
    std::fs::create_dir_all(&folder).expect("folder");
    let manifest = r#"{"manifest_version": 3, "name": "Notes", "version": "1.0"}"#;
    std::fs::write(folder.join("manifest.json"), manifest).expect("manifest");
    let create = json!({"meta": {"name": "Shop"}});
    checked(&mut calls, 1, "profiles.create", create, None).await;
    let install = json!({"profile": "Shop", "path": folder.to_string_lossy(), "pin": true});
    checked(&mut calls, 2, "extensions.install", install, None).await;
    let file = sender.layout.root().join("shop.lbprofile");
    let export = json!({"profiles": ["Shop"], "to": file.to_string_lossy(), "mode": "copy",
        "protect": {"password": "a long password"}});
    checked(&mut calls, 3, "profiles.export", export, None).await;

    let preview = json!({"path": file.to_string_lossy(), "password": "a long password"});
    let preview = checked(&mut there, 4, "profiles.import_preview", preview, None).await;
    let carried = &preview["result"]["profiles"][0]["extensions"];
    let id = extension_of(&mut calls, "Shop").await["id"].clone();
    assert_eq!(*carried, json!([id]), "a waiting package is announced too");

    let off = import(&mut there, &file, false).await;
    let one = extension_of(&mut there, &off).await;
    assert_eq!(
        (&one["id"], &one["enabled"], &one["pinned"]),
        (&id, &json!(false), &json!(true))
    );
    let on = import(&mut there, &file, true).await;
    assert_ne!(on, off);
    assert_eq!(extension_of(&mut there, &on).await["enabled"], true);
}
