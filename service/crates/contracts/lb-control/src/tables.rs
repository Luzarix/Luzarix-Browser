//! Method and event tables of `lbc/1` and its JSON Schema, checked in as `docs/reference/control.schema.json`.
//!
//! `x-lbc-methods`: what the service calls on the engine. `x-lbc-engine-methods`: what the engine calls on the
//! service. `x-lbc-events`: what the engine sends.

use lb_rpc::{CatalogEntry, catalog_table};
use schemars::generate::SchemaSettings;
use serde_json::{Value, json};

use crate::carry::InputCarry;
use crate::cdp::{CdpClose, CdpClosed, CdpMessage, CdpOpen, CdpSend};
use crate::contexts::{
    ContextsClose, ContextsCompact, ContextsDigest, ContextsFlush, ContextsOpen,
};
use crate::element::{ElementFiles, ElementLocate};
use crate::extensions::{
    EngineExtensionsInstall, EngineExtensionsList, EngineExtensionsRemove, EngineExtensionsUpdate,
};
use crate::host::{
    HostChildCrashed, HostHello, HostLogLevel, HostReady, HostShutdown, HostStats, HostWarning,
    HostWindowsClosed,
};
use crate::marked::PagesMarked;
use crate::{CONTROL_VERSION, passthrough};

/// The service's own calls on the engine; the passed-through groups follow them.
pub const SERVICE_METHODS: &[CatalogEntry] = &[
    CatalogEntry::method::<HostStats>(),
    CatalogEntry::method::<HostLogLevel>(),
    CatalogEntry::method::<HostShutdown>(),
    CatalogEntry::method::<ContextsOpen>(),
    CatalogEntry::method::<ContextsClose>(),
    CatalogEntry::method::<ContextsFlush>(),
    CatalogEntry::method::<ContextsCompact>(),
    CatalogEntry::method::<ContextsDigest>(),
    CatalogEntry::method::<ElementLocate>(),
    CatalogEntry::method::<ElementFiles>(),
    CatalogEntry::method::<InputCarry>(),
    CatalogEntry::method::<PagesMarked>(),
    CatalogEntry::method::<EngineExtensionsList>(),
    CatalogEntry::method::<EngineExtensionsInstall>(),
    CatalogEntry::method::<EngineExtensionsUpdate>(),
    CatalogEntry::method::<EngineExtensionsRemove>(),
    CatalogEntry::method::<CdpOpen>(),
    CatalogEntry::method::<CdpSend>(),
    CatalogEntry::method::<CdpClose>(),
];

/// The engine's calls on the service.
pub const ENGINE_METHODS: &[CatalogEntry] = &[CatalogEntry::method::<HostHello>()];

/// The host's own events; the passed-through events follow them.
pub const HOST_EVENTS: &[CatalogEntry] = &[
    CatalogEntry::event::<HostReady>(),
    CatalogEntry::event::<HostChildCrashed>(),
    CatalogEntry::event::<HostWarning>(),
    CatalogEntry::event::<HostWindowsClosed>(),
    CatalogEntry::event::<CdpMessage>(),
    CatalogEntry::event::<CdpClosed>(),
];

/// `$id` of the schema.
pub const SCHEMA_ID: &str = "urn:luzarix-browser:lbc:1";

/// Message of an `lbc/1` channel (errors use the `lba/1` error object).
pub type Message = lb_api::Message;

/// The schema as a JSON value.
pub fn control_schema() -> Value {
    let mut generator = SchemaSettings::draft2020_12().into_generator();
    let service = SERVICE_METHODS.iter().chain(passthrough::methods());
    let methods = catalog_table(&mut generator, service);
    let engine = catalog_table(&mut generator, ENGINE_METHODS);
    let events = catalog_table(
        &mut generator,
        HOST_EVENTS.iter().chain(passthrough::EVENTS),
    );
    let mut root = generator.into_root_schema_for::<Message>().to_value();
    if let Some(object) = root.as_object_mut() {
        object.insert("$id".into(), json!(SCHEMA_ID));
        object.insert(
            "title".into(),
            json!(format!("lbc/1 {CONTROL_VERSION} message")),
        );
        object.insert("x-lbc-version".into(), json!(CONTROL_VERSION));
        object.insert("x-lbc-methods".into(), methods);
        object.insert("x-lbc-engine-methods".into(), engine);
        object.insert("x-lbc-events".into(), events);
    }
    root
}

/// The schema as checked in: pretty JSON with a final newline.
pub fn control_schema_text() -> String {
    let mut text = serde_json::to_string_pretty(&control_schema()).unwrap_or_default();
    text.push('\n');
    text
}
