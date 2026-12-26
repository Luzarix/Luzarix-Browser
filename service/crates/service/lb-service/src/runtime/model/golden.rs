//! The engine models of checked-in profiles. `engine/build/profile_model.py` builds the same models in Python and is
//! compared with the same files, so a change of the building on one side fails a test.
//!
//! Regenerate: set `LB_WRITE_SCHEMAS=1` and run `cargo test -p lb-service --lib golden`.

use std::path::Path;

use lb_profile_schema::{Profile, ProfileState};
use serde_json::{Value, json};

use super::engine_model;

const FOLDER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../tests/fixtures/engine_models"
);

fn part<T: serde::de::DeserializeOwned>(file: &Value, name: &str) -> T {
    serde_json::from_value(file[name].clone()).expect(name)
}

fn compare(path: &Path) {
    let text = std::fs::read_to_string(path).expect("the file reads");
    let file: Value = serde_json::from_str(&text).expect("JSON");
    let profile: Profile = part(&file, "profile");
    let state: ProfileState = part(&file, "state");
    let catalog = lb_catalog::builtin::catalog().expect("the built-in catalogue");
    let model = engine_model(catalog, &profile, &state);
    let model = serde_json::to_value(model).expect("the model");
    if std::env::var_os("LB_WRITE_SCHEMAS").is_some() {
        let whole = json!({"profile": profile, "state": state, "model": model});
        let pretty = serde_json::to_string_pretty(&whole).expect("JSON");
        std::fs::write(path, pretty + "\n").expect("the file writes");
        return;
    }
    assert_eq!(
        file["model"],
        model,
        "{} is out of date: run `LB_WRITE_SCHEMAS=1 cargo test -p lb-service --lib golden` and check \
         engine/build/profile_model.py",
        path.display()
    );
}

#[test]
fn golden_profiles_give_their_engine_models() {
    let files: Vec<_> = std::fs::read_dir(FOLDER)
        .expect("the folder")
        .map(|entry| entry.expect("an entry").path())
        .collect();
    assert!(files.len() >= 3, "{files:?}");
    files.iter().for_each(|path| compare(path));
}
