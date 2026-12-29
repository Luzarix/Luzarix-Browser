//! `docs/reference/api.schema.json` is generated from the types and must stay in sync with them; the method and event
//! tables hold every method of the API 1.0 exactly once.
//!
//! Regenerate: set `LB_WRITE_SCHEMAS=1` and run `cargo test -p lb-api --test schema`.

use std::collections::BTreeSet;
use std::path::PathBuf;

use lb_api::{api_schema, api_schema_text, events, methods};

fn docs() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../docs/reference")
}

#[test]
fn checked_in_schema_matches_the_types() {
    let generated = api_schema_text();
    let path = docs().join("api.schema.json");
    if std::env::var_os("LB_WRITE_SCHEMAS").is_some() {
        std::fs::write(&path, &generated).expect("write docs/reference/api.schema.json");
    }
    let checked_in = std::fs::read_to_string(&path)
        .unwrap_or_default()
        .replace("\r\n", "\n");
    assert!(
        checked_in == generated,
        "docs/reference/api.schema.json is out of date: run `LB_WRITE_SCHEMAS=1 cargo test -p lb-api --test schema`"
    );
}

/// Every method of the API 1.0: the method table of the service and the profile transfer methods.
const REQUIRED: &[&str] = &[
    "session.hello",
    "service.info",
    "service.settings.get",
    "service.settings.set",
    "service.remote_access.status",
    "service.remote_access.token",
    "service.remote_access.replace_token",
    "service.shutdown",
    "engines.list",
    "engines.install",
    "engines.install_state",
    "engines.cancel_install",
    "engines.remove",
    "engines.check_updates",
    "profiles.list",
    "profiles.get",
    "profiles.create",
    "profiles.update",
    "profiles.delete",
    "profiles.clone",
    "profiles.export_preview",
    "profiles.export",
    "profiles.import_preview",
    "profiles.import",
    "profiles.reclaim",
    "profiles.start",
    "profiles.stop",
    "profiles.kill",
    "profiles.check_leaks",
    "profiles.change_exit",
    "folders.list",
    "folders.create",
    "folders.rename",
    "folders.set_color",
    "folders.delete",
    "fingerprint.generate",
    "fingerprint.validate",
    "fingerprint.catalog.list",
    "transfer.identity",
    "transfer.contacts.list",
    "transfer.contacts.add",
    "transfer.contacts.remove",
    "proxies.list",
    "proxies.add",
    "proxies.update",
    "proxies.delete",
    "proxies.check",
    "proxies.rotate",
    "proxies.import",
    "tor.status",
    "tor.countries",
    "pages.list",
    "pages.open",
    "pages.close",
    "pages.activate",
    "pages.navigate",
    "pages.reload",
    "pages.back",
    "pages.forward",
    "pages.resize",
    "pages.screenshot",
    "pages.pdf",
    "input.mouse",
    "input.key",
    "input.text",
    "input.wheel",
    "input.touch",
    "input.move_to",
    "input.schedule",
    "input.drag",
    "clipboard.get",
    "clipboard.set",
    "tracer.snapshot",
    "tracer.at_point",
    "tracer.query",
    "tracer.diff",
    "tracer.watch",
    "tracer.unwatch",
    "element.click",
    "element.type",
    "element.select",
    "element.hover",
    "element.focus",
    "element.scroll_into_view",
    "element.upload",
    "element.screenshot",
    "frames.open",
    "frames.close",
    "stream.start",
    "stream.stop",
    "cookies.get",
    "cookies.set",
    "cookies.delete",
    "cookies.import",
    "cookies.export",
    "storage.clear",
    "downloads.list",
    "downloads.set_dir",
    "downloads.cancel",
    "dialogs.answer",
    "permissions.set",
    "network.log.subscribe",
    "network.rules.set",
    "script.evaluate",
    "automation.cdp.enable",
    "automation.cdp.disable",
    "extensions.list",
    "extensions.install",
    "extensions.update",
    "extensions.remove",
    "extensions.library.list",
    "extensions.library.remove",
];

#[test]
fn the_method_table_is_complete_and_has_no_duplicates() {
    let names: Vec<&str> = methods::all().map(|entry| entry.name).collect();
    let unique: BTreeSet<&str> = names.iter().copied().collect();
    assert_eq!(unique.len(), names.len(), "a method is listed twice");
    let required: BTreeSet<&str> = REQUIRED.iter().copied().collect();
    let missing: Vec<_> = required.difference(&unique).collect();
    let extra: Vec<_> = unique.difference(&required).collect();
    assert!(missing.is_empty(), "missing methods: {missing:?}");
    assert!(extra.is_empty(), "methods not in the 1.0 list: {extra:?}");
}

#[test]
fn every_method_and_event_has_typed_schemas() {
    let schema = api_schema();
    let table = schema["x-lba-methods"].as_object().expect("methods table");
    assert_eq!(table.len(), REQUIRED.len());
    for (name, row) in table {
        assert!(row["params"].is_object(), "{name}: params");
        assert!(row["result"].is_object(), "{name}: result");
    }
    let events = schema["x-lba-events"].as_object().expect("events table");
    assert_eq!(events.len(), events::EVENTS.len());
    assert!(events.values().all(|row| row["params"].is_object()));
}

#[test]
fn definition_names_never_collide() {
    let schema = api_schema();
    for name in schema["$defs"].as_object().expect("$defs").keys() {
        assert!(
            !name.ends_with(|c: char| c.is_ascii_digit()),
            "{name}: two types share a schema name; rename one"
        );
    }
}
