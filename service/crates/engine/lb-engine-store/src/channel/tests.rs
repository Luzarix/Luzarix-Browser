//! What a service takes from `updates.json`: signed manifests of a trusted key, whatever else the document holds.

use lb_formats::engine_manifest::ReleaseUpdates;
use serde_json::{Value, json};

use super::{ChannelReleases, choose, releases_of};

const RELEASE_SEED: [u8; 32] = [11; 32];
const STRANGER_SEED: [u8; 32] = [12; 32];

fn manifest(version: &str, build: u32) -> Value {
    let (os, arch) = super::host_platform();
    json!({
        "format": "lbe/1", "version": version, "build": build, "released_at": "2026-12-28T10:00:00Z",
        "pace": "quick", "min_service": "0.1.0",
        "assets": [{"name": "engine.zip", "kind": "engine", "os": os, "arch": arch, "size": 1,
            "sha256": "0".repeat(64), "url": "https://example.invalid/engine.zip"}]
    })
}

fn signed(version: &str, build: u32) -> Value {
    lb_signing::sign(&manifest(version, build), &RELEASE_SEED)
}

/// Reads a document as the release page has it: the program's own update around the engine releases.
fn read(manifests: &[Value], withdrawn: &Value) -> ChannelReleases {
    let document = json!({
        "version": "0.1.1", "notes": "New", "pub_date": "2026-12-29T10:00:00Z",
        "platforms": {"windows-x86_64": {"signature": "s", "url": "https://example.invalid/setup.exe"}},
        "engine": {"format": "lbe/1", "manifests": manifests, "withdrawn": withdrawn,
            "source": {"commit": "c0de"}}
    });
    let updates: ReleaseUpdates = serde_json::from_value(document).expect("updates");
    releases_of(updates, &[lb_signing::public_key(&RELEASE_SEED)])
}

#[test]
fn the_newest_signed_release_is_chosen() {
    let list = [signed("159.0.8154.58", 2), signed("159.0.8154.113", 1)];
    let releases = read(&list, &json!([]));
    assert_eq!(releases.refused, Vec::<String>::new());
    let newest = choose(&releases, "0.1.1", None).expect("a release");
    assert_eq!(newest.version.0, "159.0.8154.113");
}

#[test]
fn a_manifest_that_is_not_valid_does_not_spoil_the_others() {
    let mut changed = signed("159.0.8154.150", 1);
    changed["assets"][0]["url"] = json!("https://example.invalid/another.zip");
    let mut unknown = manifest("159.0.8154.151", 1);
    unknown["member"] = json!("of a later format");
    let list = [
        changed,
        lb_signing::sign(&manifest("159.0.8154.152", 1), &STRANGER_SEED),
        lb_signing::sign(&unknown, &RELEASE_SEED),
        json!("engine-159.0.8154.153-lb1.json"),
        signed("159.0.8154.113", 1),
    ];
    let releases = read(&list, &json!([]));
    assert_eq!(releases.manifests.len(), 1);
    assert_eq!(releases.manifests[0].version.0, "159.0.8154.113");
    assert_eq!(releases.refused.len(), 4);
    assert!(releases.refused[0].starts_with("engine 159.0.8154.150-lb1: "));
}

#[test]
fn a_release_taken_back_is_not_chosen() {
    let list = [signed("159.0.8154.58", 2), signed("159.0.8154.113", 1)];
    let back = json!([{"version": "159.0.8154.113", "build": 1, "reason": "Recognised.", "since": "2027-01-01"}]);
    let releases = read(&list, &back);
    let newest = choose(&releases, "0.1.1", None).expect("a release");
    assert_eq!(newest.version.0, "159.0.8154.58");
}

#[test]
fn a_document_without_engines_is_no_channel() {
    assert!(serde_json::from_value::<ReleaseUpdates>(json!({"version": "0.1.1"})).is_err());
}
