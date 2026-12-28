//! Shared helpers of the contract tests: the docs folder, the examples and schema validators.

#![allow(dead_code, unreachable_pub)]

use std::path::PathBuf;

use jsonschema::Validator;
use lb_profile_schema::{Profile, ProfileState, ValidationReport, profile_schema};
use serde_json::{Value, json};

/// The repository's `docs/` folder.
pub fn docs() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../docs/reference")
}

/// Which document of the contract an example is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Profile,
    State,
    Report,
}

impl Kind {
    fn of(name: &str) -> Self {
        if name.starts_with("profile-state-") {
            Self::State
        } else if name.starts_with("profile-report-") {
            Self::Report
        } else {
            Self::Profile
        }
    }

    fn definition(self) -> Option<&'static str> {
        match self {
            Self::Profile => None,
            Self::State => Some("ProfileState"),
            Self::Report => Some("ValidationReport"),
        }
    }

    /// Parses the JSON into the type of this kind.
    pub fn parse(self, json: &Value) -> Result<(), serde_json::Error> {
        match self {
            Self::Profile => serde_json::from_value::<Profile>(json.clone()).map(drop),
            Self::State => serde_json::from_value::<ProfileState>(json.clone()).map(drop),
            Self::Report => serde_json::from_value::<ValidationReport>(json.clone()).map(drop),
        }
    }
}

/// One example file.
pub struct Example {
    pub name: String,
    pub kind: Kind,
    pub json: Value,
}

/// Every `docs/reference/examples/profile-*.json`.
pub fn examples() -> Vec<Example> {
    let mut all = Vec::new();
    for entry in std::fs::read_dir(docs().join("examples")).expect("docs/reference/examples") {
        let path = entry.expect("entry").path();
        let name = path
            .file_name()
            .expect("name")
            .to_string_lossy()
            .to_string();
        if !(name.starts_with("profile-") && name.ends_with(".json")) {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("readable example");
        let json = serde_json::from_str(&text).expect("example is JSON");
        all.push(Example {
            kind: Kind::of(&name),
            name,
            json,
        });
    }
    all.sort_by(|a, b| a.name.cmp(&b.name));
    all
}

/// A validator of the generated schema for one kind of document, with format checks on.
pub fn validator_for(kind: Kind) -> Validator {
    let root = profile_schema();
    let schema = match kind.definition() {
        None => root,
        Some(name) => json!({
            "$schema": root["$schema"],
            "$defs": root["$defs"],
            "$ref": format!("#/$defs/{name}"),
        }),
    };
    jsonschema::options()
        .should_validate_formats(true)
        .build(&schema)
        .expect("the generated schema compiles")
}
