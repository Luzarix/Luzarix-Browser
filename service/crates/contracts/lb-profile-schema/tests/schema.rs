//! `docs/reference/profile.schema.json` is generated from the types and must stay in sync with them; every example in
//! `docs/reference/examples/profile-*.json` validates against the schema and parses into the types.
//!
//! Regenerate: set `LB_WRITE_SCHEMAS=1` and run `cargo test -p lb-profile-schema --test schema`.

mod support;

use lb_profile_schema::profile_schema_text;
use support::{Kind, docs, examples, validator_for};

#[test]
fn checked_in_schema_matches_the_types() {
    let generated = profile_schema_text();
    let path = docs().join("profile.schema.json");
    if std::env::var_os("LB_WRITE_SCHEMAS").is_some() {
        std::fs::write(&path, &generated).expect("write docs/reference/profile.schema.json");
    }
    let checked_in = std::fs::read_to_string(&path)
        .unwrap_or_default()
        .replace("\r\n", "\n");
    assert!(
        checked_in == generated,
        "docs/reference/profile.schema.json is out of date: run `LB_WRITE_SCHEMAS=1 cargo test -p lb-profile-schema --test schema`"
    );
}

#[test]
fn examples_validate_against_the_schema() {
    let all = examples();
    assert!(
        all.len() >= 5,
        "expected profile, state and report examples"
    );
    for example in &all {
        let validator = validator_for(example.kind);
        let errors: Vec<String> = validator
            .iter_errors(&example.json)
            .map(|e| format!("{} at {}", e, e.instance_path()))
            .collect();
        assert!(errors.is_empty(), "{}: {errors:#?}", example.name);
    }
}

#[test]
fn examples_parse_into_the_types() {
    for example in examples() {
        let parsed = example.kind.parse(&example.json);
        assert!(parsed.is_ok(), "{}: {:?}", example.name, parsed.err());
    }
}

#[test]
fn every_kind_has_an_example() {
    let all = examples();
    for kind in [Kind::Profile, Kind::State, Kind::Report] {
        assert!(all.iter().any(|e| e.kind == kind), "no example of {kind:?}");
    }
}
