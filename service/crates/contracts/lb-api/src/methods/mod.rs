//! Methods of `lba/1`: one module per group, one file per method.

pub mod automation;
pub mod clipboard;
pub mod cookies;
pub mod dialogs;
pub mod downloads;
pub mod element;
pub mod engines;
pub mod extensions;
pub mod fingerprint;
pub mod folders;
pub mod frames;
pub mod input;
pub mod network;
pub mod pages;
pub mod permissions;
pub mod profiles;
pub mod proxies;
pub mod script;
pub mod service;
pub mod storage;
pub mod stream;
pub mod tor;
pub mod tracer;
pub mod transfer;

use lb_rpc::CatalogEntry;

use crate::session::SessionHello;

/// `session.hello`, the only method of the `session` group.
const SESSION: &[CatalogEntry] = &[CatalogEntry::method::<SessionHello>()];

/// Every method table, in the order of `docs/reference/api.md`.
pub const GROUPS: &[&[CatalogEntry]] = &[
    SESSION,
    service::METHODS,
    engines::METHODS,
    profiles::METHODS,
    folders::METHODS,
    fingerprint::METHODS,
    transfer::METHODS,
    proxies::METHODS,
    tor::METHODS,
    pages::METHODS,
    input::METHODS,
    clipboard::METHODS,
    tracer::METHODS,
    element::METHODS,
    frames::METHODS,
    stream::METHODS,
    cookies::METHODS,
    storage::METHODS,
    downloads::METHODS,
    dialogs::METHODS,
    permissions::METHODS,
    network::METHODS,
    script::METHODS,
    automation::METHODS,
    extensions::METHODS,
];

/// Every method, in table order.
pub fn all() -> impl Iterator<Item = &'static CatalogEntry> {
    GROUPS.iter().flat_map(|group| group.iter())
}
