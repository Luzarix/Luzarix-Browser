//! Files from someone else's hands: a real export is opened, changed the way an attacker would, signed again (so
//! the signature is valid) and must still be refused, with nothing left in the staging folder.

mod common;

use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};

use common::{PROFILE_ID, identity, request, scratch, sender_profile};
use lb_transfer::crypto::encryption::{Protect, decrypt, encrypt};
use lb_transfer::export::archive::append;
use lb_transfer::{TransferIdentity, TransferProblem};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

type Entries = Vec<(String, Vec<u8>)>;

struct Case {
    root: PathBuf,
    file: PathBuf,
    sender: TransferIdentity,
    recipient: TransferIdentity,
}

fn exported(name: &str) -> Case {
    let root = scratch(name);
    let source = sender_profile(&root.join("sender"));
    let (sender, recipient) = (identity(1), identity(2));
    let file = root.join("shop.lbprofile");
    let protect = Protect::Recipients(vec![recipient.recipient_code()]);
    lb_transfer::export::export(
        &request(&file, protect, &root.join("scratch")),
        &[source],
        &sender,
        |_, _| {},
    )
    .expect("export");
    Case {
        root,
        file,
        sender,
        recipient,
    }
}

fn open(case: &Case) -> (Value, Entries) {
    let reader = decrypt(
        BufReader::new(std::fs::File::open(&case.file).expect("file")),
        &case.recipient,
        None,
    )
    .expect("decrypt");
    let mut archive = tar::Archive::new(lb_transfer::compress::decompress(reader).expect("zstd"));
    let mut entries = Vec::new();
    for entry in archive.entries().expect("entries") {
        let mut entry = entry.expect("entry");
        let path = String::from_utf8(entry.path_bytes().into_owned()).expect("utf-8");
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).expect("read");
        entries.push((path, bytes));
    }
    let manifest = serde_json::from_slice(&entries.remove(0).1).expect("manifest");
    (manifest, entries)
}

fn write(case: &Case, manifest: &Value, entries: &Entries, signer: &TransferIdentity) -> PathBuf {
    let mut tar = tar::Builder::new(Vec::new());
    let signed = serde_json::to_vec(&signer.sign(manifest)).expect("json");
    append(
        &mut tar,
        "manifest.json",
        signed.len() as u64,
        signed.as_slice(),
    )
    .expect("manifest");
    for (path, bytes) in entries {
        append(&mut tar, path, bytes.len() as u64, bytes.as_slice()).expect("entry");
    }
    let raw = tar.into_inner().expect("tar");
    let target = case.root.join("hostile.lbprofile");
    let mut out = encrypt(
        &Protect::Recipients(vec![case.recipient.recipient_code()]),
        std::fs::File::create(&target).expect("file"),
    )
    .expect("age");
    lb_transfer::compress::compress(raw.as_slice(), raw.len() as u64, &mut out).expect("zstd");
    out.finish().expect("finish");
    target
}

fn line(path: &str, bytes: &[u8], class: &str, part: &str) -> Value {
    let sha: String = Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    json!({"path": path, "size": bytes.len(), "sha256": sha, "class": class, "part": part})
}

fn refused(case: &Case, file: &Path, needle: &str) {
    let staging = case.root.join("recipient/profiles/.import-x");
    let error = lb_transfer::import::unpack(file, &case.recipient, None, &staging, |_, _| ())
        .expect_err(needle);
    assert_eq!(error.problem, TransferProblem::Rejected, "{error}");
    assert!(error.message.contains(needle), "{needle:?} not in {error}");
    assert!(!staging.exists(), "nothing stays behind ({needle})");
}

fn data(relative: &str) -> String {
    format!("profiles/{PROFILE_ID}/data/{relative}")
}

#[test]
fn hostile_paths_and_entries_are_refused() {
    let case = exported("paths");
    let (manifest, entries) = open(&case);
    let evil = data("../../evil.txt");
    let mut traversal = manifest.clone();
    traversal["contents"]
        .as_array_mut()
        .expect("contents")
        .push(line(&evil, b"x", "data", "site_data"));
    let mut with_evil = entries.clone();
    with_evil.push((evil, b"x".to_vec()));
    refused(
        &case,
        &write(&case, &traversal, &with_evil, &case.sender),
        "not an allowed path",
    );
    let mut extra = entries.clone();
    extra.push((data("Default/Preferences.bak"), b"x".to_vec()));
    refused(
        &case,
        &write(&case, &manifest, &extra, &case.sender),
        "not in the manifest",
    );
    let lock = data("lockfile");
    let mut local = manifest.clone();
    local["contents"]
        .as_array_mut()
        .expect("contents")
        .push(line(&lock, b"", "data", "site_data"));
    let mut with_lock = entries.clone();
    with_lock.push((lock, Vec::new()));
    refused(
        &case,
        &write(&case, &local, &with_lock, &case.sender),
        "not transferable",
    );
    let mut missing = entries.clone();
    missing.pop();
    refused(
        &case,
        &write(&case, &manifest, &missing, &case.sender),
        "missing",
    );
}

#[test]
fn bombs_hashes_and_signatures_are_refused() {
    let case = exported("bombs");
    let (manifest, entries) = open(&case);
    let mut bomb = manifest.clone();
    bomb["contents"][5]["size"] = json!(9u64 << 30);
    refused(
        &case,
        &write(&case, &bomb, &entries, &case.sender),
        "too large",
    );
    let mut ratio = manifest.clone();
    for content in ratio["contents"]
        .as_array_mut()
        .expect("contents")
        .iter_mut()
        .skip(4)
    {
        content["size"] = json!(4u64 << 30);
    }
    refused(
        &case,
        &write(&case, &ratio, &entries, &case.sender),
        "decompression bomb",
    );
    let mut changed = entries.clone();
    let last = changed.len() - 1;
    changed[last].1[0] ^= 0x55;
    refused(
        &case,
        &write(&case, &manifest, &changed, &case.sender),
        "SHA-256",
    );
    let tampered = case.root.join("tampered.lbprofile");
    retarget(&case, &tampered);
    refused(&case, &tampered, "signature");
}

/// Changes a byte of the signed manifest without signing it again.
fn retarget(case: &Case, target: &Path) {
    let (manifest, entries) = open(case);
    let mut manifest = case.sender.sign(&manifest);
    manifest["sender"]["name"] = json!("Someone else");
    let mut tar = tar::Builder::new(Vec::new());
    let bytes = serde_json::to_vec(&manifest).expect("json");
    append(
        &mut tar,
        "manifest.json",
        bytes.len() as u64,
        bytes.as_slice(),
    )
    .expect("manifest");
    for (path, data) in &entries {
        append(&mut tar, path, data.len() as u64, data.as_slice()).expect("entry");
    }
    let raw = tar.into_inner().expect("tar");
    let mut out = encrypt(
        &Protect::Recipients(vec![case.recipient.recipient_code()]),
        std::fs::File::create(target).expect("file"),
    )
    .expect("age");
    lb_transfer::compress::compress(raw.as_slice(), raw.len() as u64, &mut out).expect("zstd");
    out.finish().expect("finish");
}
