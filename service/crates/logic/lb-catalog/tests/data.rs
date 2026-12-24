//! The built-in data loads and checks, every file of `data/` is built in, and broken data is refused.

use std::path::Path;

use lb_catalog::{Catalog, builtin};
use lb_profile_schema::CatalogRef;
use lb_profile_schema::catalog_ref::SetId;
use lb_profile_schema::device::os::OsName;

fn reference(id: &str) -> CatalogRef {
    CatalogRef {
        set: SetId(id.into()),
        version: 1,
    }
}

#[test]
fn every_data_file_is_built_in_and_valid() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    let mut on_disk = Vec::new();
    for kind in std::fs::read_dir(&data)
        .expect("data")
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_dir())
    {
        for file in std::fs::read_dir(kind.path())
            .expect("kind")
            .filter_map(Result::ok)
        {
            if file.path().extension().is_some_and(|e| e == "json") {
                on_disk.push(format!(
                    "{}/{}",
                    kind.file_name().to_string_lossy(),
                    file.file_name().to_string_lossy()
                ));
            }
        }
    }
    on_disk.sort();
    let built: Vec<String> = builtin::FILES
        .iter()
        .map(|(name, _)| (*name).to_string())
        .collect();
    assert_eq!(on_disk, built, "builtin::FILES lists every data file");
    builtin::catalog().expect("the built-in catalogue is valid");
}

#[test]
fn language_sets_resolve_through_their_packs() {
    let catalog = builtin::catalog().expect("catalogue");
    let english = catalog
        .font_families(&reference("windows-11/en-US"))
        .expect("en-US");
    let japanese = catalog
        .font_families(&reference("windows-11/ja-JP"))
        .expect("ja-JP");
    assert!(english.contains(&"Segoe UI".to_string()) && english.contains(&"Arial".to_string()));
    assert!(
        japanese.len() > english.len(),
        "the Japanese pack adds families"
    );
    assert!(
        catalog
            .font_families(&reference("windows-11/xx-XX"))
            .is_none()
    );
}

fn font_file(records: &str) -> String {
    format!(r#"{{"format": "lb-catalog/1", "kind": "font_sets", "records": [{records}]}}"#)
}

const SOURCE: &str =
    r#""source": {"origin": "test", "reference": "unit test", "collected_at": "2026-12-04"}"#;

#[test]
fn broken_data_is_refused() {
    let twice = font_file(&format!(
        r#"{{"id": "w/base", "version": 1, {SOURCE}, "os": "windows", "os_version": "11", "families": ["Arial", "Arial"]}}"#
    ));
    assert!(
        Catalog::from_files([("a.json", twice.as_str())]).is_err(),
        "a family twice"
    );
    let dangling = font_file(&format!(
        r#"{{"id": "w/en", "version": 1, {SOURCE}, "os": "windows", "os_version": "11", "includes": ["w/none"]}}"#
    ));
    assert!(
        Catalog::from_files([("b.json", dangling.as_str())]).is_err(),
        "an unknown include"
    );
    let undated = font_file(
        r#"{"id": "w/base", "version": 1, "source": {"origin": "test", "reference": "x", "collected_at": "today"}, "os": "windows", "os_version": "11", "families": ["Arial"]}"#,
    );
    assert!(
        Catalog::from_files([("c.json", undated.as_str())]).is_err(),
        "an undated origin"
    );
    let zero = font_file(&format!(
        r#"{{"id": "w/base", "version": 0, {SOURCE}, "os": "windows", "os_version": "11", "families": ["Arial"]}}"#
    ));
    assert!(
        Catalog::from_files([("d.json", zero.as_str())]).is_err(),
        "version 0"
    );
    assert!(
        Catalog::from_files([(
            "e.json",
            r#"{"format": "other", "kind": "font_sets", "records": []}"#
        )])
        .is_err()
    );
}

/// Every layout says what its keys type, and what its dead keys make of the next one.
#[test]
fn the_keyboards_know_what_their_keys_type() {
    let catalog = builtin::catalog().expect("catalogue");
    for layout in &catalog.keyboard_layouts {
        let id = &layout.id.0;
        let typing = layout
            .typing
            .as_ref()
            .unwrap_or_else(|| panic!("{id} types nothing"));
        assert!(typing.keys.len() >= 46, "{id}");
        for (code, key) in &typing.keys {
            assert!(key.types.len() <= 4, "{id} {code}");
            for level in &key.dead {
                let accent = key.types[*level].unwrap_or_else(|| panic!("{id} {code}: no accent"));
                assert!(typing.dead.contains_key(&accent), "{id} {code}: {accent}");
            }
        }
    }
    let german = catalog.keyboard(OsName::Windows, "de-AT").expect("German");
    assert_eq!(german.id.0, "windows/de-DE");
    assert_eq!(german.keys["KeyY"], "z");
}
