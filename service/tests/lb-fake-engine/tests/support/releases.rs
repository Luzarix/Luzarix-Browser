//! Test engine releases: a zip whose `chrome.exe` is the fake engine, a signed `lbe/1` manifest, `channel.json`.

use std::io::Write;
use std::path::Path;

use lb_profile_schema::Timestamp;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// The seed of the test release key (a public test value).
pub const RELEASE_SEED: [u8; 32] = [11; 32];

/// The seed of a key the service does not trust.
pub const STRANGER_SEED: [u8; 32] = [12; 32];

/// The engine zip name of a release.
pub fn zip_name(version: &str, build: u32) -> String {
    format!("luzarix-browser-engine-{version}-lb{build}-windows-x86_64.zip")
}

/// `padding`: bytes more, for an archive as heavy as wanted.
fn engine_zip(target: &Path, padding: usize) {
    let file = std::fs::File::create(target).expect("zip");
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default();
    zip.start_file("chrome.exe", options).expect("entry");
    zip.write_all(&std::fs::read(env!("CARGO_BIN_EXE_lb-fake-engine")).expect("fake engine"))
        .expect("write");
    zip.start_file("locales/en-US.pak", options).expect("entry");
    zip.write_all(b"fake locale").expect("write");
    if padding > 0 {
        let stored = options.compression_method(zip::CompressionMethod::Stored);
        zip.start_file("resources.pak", stored).expect("entry");
        zip.write_all(&vec![0x5a; padding]).expect("write");
    }
    zip.finish().expect("finish");
}

/// The manifest of a release whose zip is already in `folder` (unsigned).
pub fn manifest(folder: &Path, base: &str, version: &str, build: u32) -> Value {
    let name = zip_name(version, build);
    let bytes = std::fs::read(folder.join(&name)).expect("zip bytes");
    let sha256: String = Sha256::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    json!({
        "format": "lbe/1", "version": version, "build": build, "released_at": "2026-12-04T12:00:00Z",
        "min_service": "0.1.0",
        "assets": [{"name": name, "kind": "engine", "os": "windows", "arch": "x86_64", "size": bytes.len(),
            "sha256": sha256, "url": format!("{base}{name}")}]
    })
}

/// Publishes a release of the test key that comes out now and reaches the profiles at `pace`.
pub fn publish_now(folder: &Path, base: &str, version: &str, build: u32, pace: &str) {
    engine_zip(&folder.join(zip_name(version, build)), 0);
    let mut release = manifest(folder, base, version, build);
    let now = Timestamp(time::OffsetDateTime::now_utc());
    release["released_at"] = json!(now);
    release["pace"] = json!(pace);
    let signed = lb_signing::sign(&release, &RELEASE_SEED);
    write_manifest(folder, version, build, &signed);
}

/// Takes a release back: `channel.json` names it as withdrawn (beside a member this service does not know).
pub fn withdraw(folder: &Path, version: &str, build: u32, reason: &str) {
    let list = folder.join("channel.json");
    let bytes = std::fs::read(&list).expect("channel.json");
    let mut channel: Value = serde_json::from_slice(&bytes).expect("json");
    channel["withdrawn"] =
        json!([{"version": version, "build": build, "reason": reason, "since": "2030-01-01"}]);
    channel["written_by"] = json!("a later pipeline");
    std::fs::write(list, serde_json::to_vec_pretty(&channel).expect("json")).expect("channel");
}

/// Publishes a release signed with `seed` and lists it in `channel.json`; returns the manifest file name.
pub fn publish(folder: &Path, base: &str, version: &str, build: u32, seed: &[u8; 32]) -> String {
    engine_zip(&folder.join(zip_name(version, build)), 0);
    let signed = lb_signing::sign(&manifest(folder, base, version, build), seed);
    write_manifest(folder, version, build, &signed)
}

/// Publishes a release of the test key with an archive of about `size` bytes that comes at `pace` bytes a second.
pub fn publish_heavy(folder: &Path, base: &str, version: &str, size: usize, pace: usize) {
    let name = zip_name(version, 1);
    engine_zip(&folder.join(&name), size);
    std::fs::write(folder.join(format!("{name}.paced")), pace.to_string()).expect("pace");
    let signed = lb_signing::sign(&manifest(folder, base, version, 1), &RELEASE_SEED);
    write_manifest(folder, version, 1, &signed);
}

/// Writes a manifest as it is and lists it in `channel.json`.
pub fn write_manifest(folder: &Path, version: &str, build: u32, manifest: &Value) -> String {
    let file = format!("engine-{version}-lb{build}.json");
    std::fs::write(
        folder.join(&file),
        serde_json::to_vec_pretty(manifest).expect("json"),
    )
    .expect("manifest");
    let list = folder.join("channel.json");
    let mut channel: Value = std::fs::read(&list)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_else(|| json!({"format": "lbe/1", "manifests": []}));
    let manifests = channel["manifests"].as_array_mut().expect("list");
    if !manifests.iter().any(|m| m == &json!(file)) {
        manifests.push(json!(file));
    }
    std::fs::write(list, serde_json::to_vec_pretty(&channel).expect("json")).expect("channel");
    file
}
