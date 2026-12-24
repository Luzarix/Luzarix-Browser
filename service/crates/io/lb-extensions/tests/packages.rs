//! Packages from folders, archives and signed files.

mod support;

use std::path::{Path, PathBuf};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use lb_extensions::ExtensionProblem;
use lb_extensions::identity::id_of;
use support::{LARGE, Scratch, manifest, sample};

/// Made by another implementation (Python's `cryptography`): proofs of an RSA key of 1024 bits, of the developer's
/// with 2048 and of a P-256 one.
/// Two CRX3 files with proofs of three keys (RSA 2048, RSA 1024, P-256): the id of `signed.crx` is that of the first
/// key, the id in `other-id.crx` belongs to none of them.
fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../tests/fixtures/extensions")
        .join(name)
}

fn signed() -> PathBuf {
    fixture("signed.crx")
}

#[test]
fn a_folder_and_a_zip_of_it_are_the_same_package() {
    let scratch = Scratch::named("same");
    let library = scratch.library();
    let text = manifest("1.0");
    let mut files = sample(&text);
    let folder = scratch.folder("unpacked", &files);
    let one = library.add(&folder).expect("from the folder");
    files.push(("__MACOSX/._manifest.json", b"litter"));
    let nested: Vec<(String, &[u8])> = files
        .iter()
        .map(|(name, bytes)| (format!("notes-main/{name}"), *bytes))
        .collect();
    let nested: Vec<(&str, &[u8])> = nested.iter().map(|(n, b)| (n.as_str(), *b)).collect();
    let two = library
        .add(&scratch.zip("nested.zip", &nested))
        .expect("from the archive");
    assert_eq!(one, two);
    assert_eq!(
        (one.name.as_str(), one.version.as_str()),
        ("Sample notes", "1.0")
    );
    assert!(one.key.is_none() && !one.from_store);
    let icon = format!("data:image/png;base64,{}", STANDARD.encode(LARGE));
    assert_eq!(one.icon(), Some(icon));
    assert_eq!(library.list(), vec![one.clone()]);
    library.remove(&one.id).expect("removed");
    assert_eq!(library.list(), Vec::new());
    let gone = library.get(&one.id).expect_err("gone");
    assert_eq!(gone.problem, ExtensionProblem::Missing);
}

#[test]
fn a_signed_file_gives_the_id_of_its_developer() {
    let scratch = Scratch::named("signed");
    let package = scratch.library().add(&signed()).expect("a signed package");
    assert_eq!(
        (package.name.as_str(), package.version.as_str()),
        ("Signed sample", "1.2.3")
    );
    let key = package.key.expect("its key");
    assert_eq!(id_of(&key).0, "alippinjpkooboahlmoebdaijcnoonha");
    assert!(!package.from_store, "only the store's key says so");
}

#[test]
fn a_changed_signed_file_is_refused() {
    let scratch = Scratch::named("changed");
    let good = std::fs::read(signed()).expect("the fixture");
    let header = u32::from_le_bytes([good[8], good[9], good[10], good[11]]) as usize;
    let cases: [(usize, &str); 5] = [
        (12 + header + 40, "a byte of the archive"),
        (12 + 200, "a byte of the RSA 1024 signature"),
        (12 + 700, "a byte of the RSA 2048 signature"),
        (12 + 990, "a byte of the P-256 signature"),
        (4, "the format version"),
    ];
    for (at, what) in cases {
        let mut bad = good.clone();
        bad[at] ^= 1;
        let path = scratch.path("bad.crx");
        std::fs::write(&path, bad).expect("written");
        let refused = scratch.library().add(&path).expect_err(what);
        assert_eq!(
            refused.problem,
            ExtensionProblem::Signature,
            "{what}: {refused}"
        );
    }
    let foreign = scratch.library().add(&fixture("other-id.crx"));
    let refused = foreign.expect_err("the id of another key");
    assert_eq!(refused.problem, ExtensionProblem::Signature);
    assert!(refused.to_string().contains("by the key its id comes from"));
    let path = scratch.path("cut.crx");
    std::fs::write(&path, &good[..100]).expect("written");
    let refused = scratch.library().add(&path).expect_err("cut");
    assert_eq!(refused.problem, ExtensionProblem::Signature);
}

#[test]
fn hostile_packages_are_refused_with_their_reason() {
    let scratch = Scratch::named("hostile");
    let library = scratch.library();
    let text = manifest("1");
    let refused = |source: &Path| library.add(source).expect_err("refused").problem;
    for (name, expected) in [
        ("../evil.js", ExtensionProblem::Entry),
        ("lib/tool.exe", ExtensionProblem::Entry),
        ("LARGE.png", ExtensionProblem::Entry),
    ] {
        let mut files = sample(&text);
        files.push((name, b"x"));
        assert_eq!(refused(&scratch.zip("bad.zip", &files)), expected, "{name}");
    }
    assert!(!scratch.path("evil.js").exists() && !scratch.path("library/evil.js").exists());
    let plain = scratch.path("page.html");
    std::fs::write(&plain, "<html>").expect("written");
    assert_eq!(refused(&plain), ExtensionProblem::Kind);
    assert_eq!(refused(&scratch.path("nothing")), ExtensionProblem::Missing);
    assert_eq!(
        refused(&scratch.folder("empty", &[("a.js", b"")])),
        ExtensionProblem::Manifest
    );
    assert_eq!(library.list(), Vec::new());
    let left = std::fs::read_dir(scratch.path("library"))
        .expect("the library")
        .count();
    assert_eq!(left, 0, "nothing of a refused package stays");
}

#[test]
fn manifests_chrome_would_not_take_are_refused() {
    let scratch = Scratch::named("manifests");
    for (name, text) in [
        (
            "old",
            r#"{"manifest_version": 1, "name": "x", "version": "1"}"#,
        ),
        (
            "theme",
            r#"{"manifest_version": 3, "name": "x", "version": "1", "theme": {}}"#,
        ),
        (
            "version",
            r#"{"manifest_version": 3, "name": "x", "version": "1.a"}"#,
        ),
        (
            "name",
            r#"{"manifest_version": 3, "name": " ", "version": "1"}"#,
        ),
        (
            "key",
            r#"{"manifest_version": 3, "name": "x", "version": "1", "key": "?"}"#,
        ),
        ("json", r#"{"manifest_version": 3,"#),
    ] {
        let folder = scratch.folder(name, &[("manifest.json", text.as_bytes())]);
        let refused = scratch.library().add(&folder).expect_err(name);
        assert_eq!(
            refused.problem,
            ExtensionProblem::Manifest,
            "{name}: {refused}"
        );
    }
}
