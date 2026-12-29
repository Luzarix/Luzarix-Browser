//! Chrome's on-device translation through the service, without a download (the library and the packs are put into the
//! data folder by hand): a host finds them in its own folder, `service.info` names them, and with the setting off the
//! next host gets none. Google is not asked for a pack because of a profile that goes through Tor.

mod support;

use std::path::Path;
use std::time::Duration;

use serde_json::json;
use support::{Client, client, service, wait_states};

const LIBRARY: &str = "2025.11.24.0";
const PACK: &str = "2024.9.9.1";

fn put(folder: &Path, version: &str, file: &str) {
    let path = folder.join(version).join(file);
    std::fs::create_dir_all(path.parent().expect("a folder")).expect("folders");
    std::fs::write(&path, b"part").expect("a file");
    std::fs::write(
        folder.join(version).join("manifest.json"),
        json!({ "version": version }).to_string(),
    )
    .expect("manifest");
}

async fn run_once(events: &mut Client, calls: &mut Client, id: u64) {
    let started = calls
        .call(id, "profiles.start", json!({"profile": "T"}))
        .await;
    assert_eq!(started["result"]["status"], "starting", "{started}");
    wait_states(events, "running", 1, Duration::from_secs(30)).await;
    let stopped = calls
        .call(id + 1, "profiles.stop", json!({"profile": "T"}))
        .await;
    assert_eq!(stopped["result"]["status"], "stopped", "{stopped}");
}

#[tokio::test(flavor = "multi_thread")]
async fn hosts_get_the_translation_models_while_the_setting_is_on() {
    let (service, server) = service("translation");
    let kit = service.layout.translate_kit();
    let library = "TranslateKitFiles/libtranslatekit.dll";
    put(&kit.join("lib"), LIBRARY, library);
    put(&kit.join("models/en_es"), PACK, "en_es_nmt/model.bin");
    let mut events = client(&server, &["profile.state"]).await;
    let mut calls = client(&server, &[]).await;
    let created = calls
        .call(1, "profiles.create", json!({"meta": {"name": "T"}}))
        .await;
    assert!(created.get("result").is_some(), "{created}");
    let info = calls.call(2, "service.info", json!({})).await;
    let models = &info["result"]["translation_models"];
    assert_eq!(
        models,
        &json!({"library": LIBRARY, "language_packs": ["en_es"]})
    );
    run_once(&mut events, &mut calls, 3).await;
    let id = service.profiles.resolve("T").expect("id");
    let placed = service.layout.host_data(&id).join("TranslateKit");
    assert!(placed.join("lib").join(LIBRARY).join(library).is_file());
    let pack = placed.join("models/en_es").join(PACK);
    assert!(pack.join("en_es_nmt/model.bin").is_file());
    let mut settings = calls.call(5, "service.settings.get", json!({})).await["result"].clone();
    assert_eq!(settings["translation_models"], true, "on by default");
    settings["translation_models"] = json!(false);
    let stored = calls
        .call(6, "service.settings.set", json!({"settings": settings}))
        .await;
    assert_eq!(stored["result"]["translation_models"], false, "{stored}");
    let info = calls.call(7, "service.info", json!({})).await;
    assert!(info["result"].get("translation_models").is_none(), "{info}");
    run_once(&mut events, &mut calls, 8).await;
    assert!(
        !pack.exists() && !placed.join("lib").join(LIBRARY).exists(),
        "a host gets none while the setting is off"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_profile_through_tor_is_no_reason_to_ask_google() {
    let (service, server) = service("translation-tor");
    let mut calls = client(&server, &[]).await;
    let speaking = |name: &str, language: &str, network: serde_json::Value| {
        let locale = json!({"languages": [language]});
        json!({"meta": {"name": name}, "network": network, "locale": locale})
    };
    for (id, profile) in [
        (1, speaking("Direct", "it-IT", json!({}))),
        (2, speaking("Tor", "de-DE", json!({"tor": {}}))),
    ] {
        let created = calls.call(id, "profiles.create", profile).await;
        assert!(created.get("result").is_some(), "{created}");
    }
    let asked = lb_service::translation_models::wanted(&service);
    let folders: Vec<&str> = asked.iter().map(|pack| pack.folder).collect();
    assert!(folders.contains(&"en_it"), "{folders:?}");
    assert!(!folders.contains(&"de_en"), "{folders:?}");
}
