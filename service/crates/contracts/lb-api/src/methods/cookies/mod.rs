//! `cookies`: cookies of a profile (running or stopped).

pub mod cookie;
pub mod delete;
pub mod export;
pub mod get;
pub mod import;
pub mod set;

use lb_rpc::CatalogEntry;

/// Methods of the group, in the order of `docs/reference/api.md`.
pub const METHODS: &[CatalogEntry] = &[
    CatalogEntry::method::<get::CookiesGet>(),
    CatalogEntry::method::<set::CookiesSet>(),
    CatalogEntry::method::<delete::CookiesDelete>(),
    CatalogEntry::method::<import::CookiesImport>(),
    CatalogEntry::method::<export::CookiesExport>(),
];
