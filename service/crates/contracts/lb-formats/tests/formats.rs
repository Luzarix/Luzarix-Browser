//! The checked-in schemas match the types; the examples and `engine/profile-files.json` validate and parse; the file
//! map classifies well-known Chromium files as expected.
//!
//! Regenerate the schemas: set `LB_WRITE_SCHEMAS=1` and run `cargo test -p lb-formats --test formats`.

use std::path::{Path, PathBuf};

use lb_formats::engine_manifest::{EngineManifest, ReleaseUpdates};
use lb_formats::file_map::{FileClass, FileMap, FileRule};
use lb_formats::schema::{engines_schema, schema_text, transfer_schema};
use lb_formats::template::FingerprintTemplate;
use lb_formats::transfer_manifest::TransferManifest;
use serde_json::{Value, json};

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../..")
}

fn read_json(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).expect("readable")).expect("JSON")
}

fn drift(schema: &Value, file: &str) {
    let generated = schema_text(schema);
    let path = repo().join("docs/reference").join(file);
    if std::env::var_os("LB_WRITE_SCHEMAS").is_some() {
        std::fs::write(&path, &generated).expect("write the schema");
    }
    let checked_in = std::fs::read_to_string(&path)
        .unwrap_or_default()
        .replace("\r\n", "\n");
    assert!(
        checked_in == generated,
        "docs/reference/{file} is out of date: regenerate with LB_WRITE_SCHEMAS=1"
    );
}

#[test]
fn checked_in_schemas_match_the_types() {
    drift(&transfer_schema(), "transfer.schema.json");
    drift(&engines_schema(), "engines.schema.json");
}

fn validate(root: &Value, definition: Option<&str>, instance: &Value, what: &str) {
    let schema = match definition {
        None => root.clone(),
        Some(name) => {
            json!({ "$schema": root["$schema"], "$defs": root["$defs"], "$ref": format!("#/$defs/{name}") })
        }
    };
    let validator = jsonschema::options()
        .should_validate_formats(true)
        .build(&schema)
        .expect("compiles");
    let errors: Vec<String> = validator
        .iter_errors(instance)
        .map(|e| format!("{e} at {}", e.instance_path()))
        .collect();
    assert!(errors.is_empty(), "{what}: {errors:#?}");
}

#[test]
fn examples_validate_and_parse() {
    let examples = repo().join("docs/reference/examples");
    let manifest = read_json(&examples.join("transfer-manifest-move.json"));
    validate(&transfer_schema(), None, &manifest, "transfer manifest");
    serde_json::from_value::<TransferManifest>(manifest).expect("a transfer manifest");
    let template = read_json(&examples.join("transfer-template.json"));
    validate(
        &transfer_schema(),
        Some("FingerprintTemplate"),
        &template,
        "template",
    );
    serde_json::from_value::<FingerprintTemplate>(template).expect("a template");
    let engines = read_json(&examples.join("engines-manifest.json"));
    validate(&engines_schema(), None, &engines, "engine manifest");
    serde_json::from_value::<EngineManifest>(engines).expect("an engine manifest");
    let updates = read_json(&examples.join("updates.json"));
    validate(
        &engines_schema(),
        Some("ReleaseUpdates"),
        &updates,
        "updates",
    );
    let updates: ReleaseUpdates = serde_json::from_value(updates).expect("updates");
    for manifest in updates.engine.manifests {
        serde_json::from_value::<EngineManifest>(manifest).expect("a listed manifest");
    }
}

fn file_map() -> FileMap {
    let json = read_json(&repo().join("engine/profile-files.json"));
    validate(
        &transfer_schema(),
        Some("FileMap"),
        &json,
        "engine/profile-files.json",
    );
    serde_json::from_value(json).expect("a file map")
}

/// `*` matches within a name, `**` matches any number of folders.
fn matches(glob: &[&str], path: &[&str]) -> bool {
    match (glob.first(), path.first()) {
        (None, None) => true,
        (Some(&"**"), _) => {
            matches(&glob[1..], path) || (!path.is_empty() && matches(glob, &path[1..]))
        }
        (Some(part), Some(name)) => name_matches(part, name) && matches(&glob[1..], &path[1..]),
        _ => false,
    }
}

fn name_matches(pattern: &str, name: &str) -> bool {
    match pattern.split_once('*') {
        None => pattern == name,
        Some((head, tail)) => {
            name.starts_with(head)
                && (0..=name.len() - head.len()).any(|skip| {
                    name.is_char_boundary(head.len() + skip)
                        && name_matches(tail, &name[head.len() + skip..])
                })
        }
    }
}

fn classify<'a>(map: &'a FileMap, path: &str) -> Option<&'a FileRule> {
    let parts: Vec<&str> = path.split('/').collect();
    map.rules
        .iter()
        .find(|rule| matches(&rule.glob.split('/').collect::<Vec<_>>(), &parts))
}

#[test]
fn the_file_map_classifies_known_files() {
    let map = file_map();
    let cases = [
        ("Default/Network/Cookies", FileClass::Data),
        ("Default/Network/Cookies-journal", FileClass::Local),
        ("Default/Local Storage/leveldb/000003.log", FileClass::Data),
        ("Default/Local Storage/leveldb/LOCK", FileClass::Local),
        (
            "Default/IndexedDB/https_example.com_0.indexeddb.leveldb/000005.ldb",
            FileClass::Data,
        ),
        (
            "Default/Service Worker/CacheStorage/abc/index",
            FileClass::Data,
        ),
        ("Default/Cache/Cache_Data/f_000001", FileClass::Cache),
        ("Default/Code Cache/js/index", FileClass::Cache),
        ("GrShaderCache/data_0", FileClass::Cache),
        ("Crashpad/reports/x.dmp", FileClass::Local),
        ("Default/Preferences", FileClass::Data),
        (
            "Default/Sessions/Session_13377734612000000",
            FileClass::Data,
        ),
        ("Default/History", FileClass::Data),
        ("Local State", FileClass::Cache),
    ];
    for (path, class) in cases {
        let rule = classify(&map, path).unwrap_or_else(|| panic!("{path}: outside the map"));
        assert_eq!(rule.class, class, "{path}: matched {}", rule.glob);
    }
    assert!(
        classify(&map, "Default/Something New").is_none(),
        "unknown files must stay unclassified"
    );
}

#[test]
fn file_map_globs_are_unique() {
    let map = file_map();
    let mut globs: Vec<&str> = map.rules.iter().map(|rule| rule.glob.as_str()).collect();
    globs.sort_unstable();
    let before = globs.len();
    globs.dedup();
    assert_eq!(before, globs.len(), "a glob is listed twice");
}
