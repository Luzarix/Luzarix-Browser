//! Extensions of a profile that does not run: what it has, and what waits for its next start.

mod support;

use std::path::Path;

use lb_extensions::inherit::inherit;
use lb_extensions::pending::{FOLDER, Pending, clear, lay};
use lb_extensions::{Package, installed, manifest::older};
use lb_profile_schema::start::ExtensionId;
use serde_json::{Value, json};
use support::{Scratch, manifest, profile, sample, write};

const SETTLED: &str = "abcdefghijklmnopabcdefghijklmnop";

/// A profile with one extension of its own, one of the browser and one loaded from a folder of the computer.
fn chrome_profile(user_data: &Path) {
    let folder = user_data
        .join("Default/Extensions")
        .join(SETTLED)
        .join("1.0_0");
    write(
        &folder.join("manifest.json"),
        br#"{"manifest_version": 3, "name": "Settled", "version": "1.0"}"#,
    );
    let settings: Value = json!({
        SETTLED: {"location": 1, "path": format!("{SETTLED}\\1.0_0")},
        "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb": {"location": 5, "path": "C:\\engine\\pdf"},
        "cccccccccccccccccccccccccccccccc": {"location": 4, "path": "\\\\server\\share\\mine"},
        "dddddddddddddddddddddddddddddddd": {"location": 1, "path": "gone\\1_0"},
        "not an id": {"location": 1, "path": "x"},
    });
    let preferences = json!({"extensions": {"settings": settings, "pinned_extensions": [SETTLED]}});
    write(
        &user_data.join("Default/Secure Preferences"),
        preferences.to_string().as_bytes(),
    );
}

fn package(scratch: &Scratch, version: &str) -> Package {
    let text = manifest(version);
    let folder = scratch.folder(&format!("source-{version}"), &sample(&text));
    scratch.library().add(&folder).expect("a package")
}

fn names(user_data: &Path) -> Vec<(String, String, bool)> {
    let all = installed::read(user_data);
    all.into_iter()
        .map(|e| (e.name, e.version, e.pinned))
        .collect()
}

#[test]
fn only_what_a_user_installed_is_listed() {
    let scratch = Scratch::named("listed");
    chrome_profile(&scratch.0);
    let expected = vec![
        ("Settled".to_string(), "1.0".to_string(), true),
        ("mine".to_string(), String::new(), false),
    ];
    assert_eq!(names(&scratch.0), expected);
    assert_eq!(installed::read(&scratch.path("no profile")), Vec::new());
}

#[test]
fn changes_wait_and_reach_the_engine() {
    let scratch = Scratch::named("waiting");
    chrome_profile(&scratch.0);
    let package = package(&scratch, "2.0");
    let laid = lay(&scratch.0, &profile(1), &package).expect("laid");
    let mut pending = Pending::of(&scratch.0);
    pending.install(&laid, &package);
    pending.pin(&laid.id, true);
    let settled = ExtensionId(SETTLED.into());
    pending.remove(&settled, true).expect("noted");
    pending.save().expect("saved");
    let expected = vec![
        ("Sample notes".to_string(), "2.0".to_string(), true),
        ("mine".to_string(), String::new(), false),
    ];
    assert_eq!(names(&scratch.0), expected);
    let changes = Pending::of(&scratch.0).changes().expect("changes");
    assert_eq!(changes.install, vec![laid.clone()]);
    assert_eq!(
        (changes.remove, changes.pin),
        (vec![settled], vec![laid.id.clone()])
    );
    let mut pending = Pending::of(&scratch.0);
    pending.remove(&laid.id, false).expect("forgotten");
    pending.save().expect("saved");
    assert!(!Path::new(&laid.folder.0).exists());
    assert_eq!(names(&scratch.0).len(), 1);
    clear(&scratch.0);
    assert!(Pending::of(&scratch.0).changes().is_none());
    assert_eq!(names(&scratch.0).len(), 2);
}

#[test]
fn a_package_without_a_key_is_another_extension_in_every_profile() {
    let scratch = Scratch::named("ids");
    let (first, second) = (package(&scratch, "1.0"), package(&scratch, "1.1"));
    let lay = |user: u8, package| lay(&scratch.0, &profile(user), package).expect("laid").id;
    assert_eq!(lay(1, &first), lay(1, &second), "an update keeps the id");
    assert_ne!(lay(1, &first), lay(2, &first));
}

#[test]
fn changes_from_other_hands_are_checked() {
    let scratch = Scratch::named("checked");
    let package = package(&scratch, "1.0");
    let laid = lay(&scratch.0, &profile(1), &package).expect("laid");
    let waiting = |key: &str| json!({"name": "x", "version": "1", "key": key});
    let changes = json!({
        "install": {
            (laid.id.0.as_str()): waiting("c29tZSBvdGhlciBrZXk="),
            "../../../evil": waiting(&laid.key),
        },
        "remove": ["../x"], "pin": ["*"],
    });
    write(
        &scratch.path(FOLDER).join("changes.json"),
        changes.to_string().as_bytes(),
    );
    assert!(Pending::of(&scratch.0).changes().is_none());
}

#[test]
fn versions_are_compared_by_their_numbers() {
    assert!(older("1.9", "1.10") && older("1", "1.0.1"));
    assert!(!older("1.0", "1") && !older("2", "1.9.9"));
}

#[test]
fn a_clone_inherits_extensions_with_ids_of_its_own() {
    let scratch = Scratch::named("clone");
    let (source, target) = (scratch.path("source"), scratch.path("target"));
    chrome_profile(&source);
    let package = package(&scratch, "1.0");
    let laid = lay(&source, &profile(1), &package).expect("laid");
    let mut pending = Pending::of(&source);
    pending.install(&laid, &package);
    pending.save().expect("saved");
    let ids = inherit(
        (&profile(1), source.as_path()),
        (&profile(2), target.as_path()),
    )
    .expect("inherited");
    let of = |id: &str| {
        ids.iter()
            .find(|(from, _)| from.0 == id)
            .map(|(_, to)| to.clone())
    };
    assert_eq!(
        ids.len(),
        2,
        "one loaded from a folder of the computer stays behind"
    );
    assert_ne!(of(&laid.id.0), Some(laid.id.clone()));
    let again = lay(&source, &profile(2), &package).expect("laid").id;
    assert_eq!(of(&laid.id.0), Some(again));
    assert_eq!(names(&target).len(), 2);
}
