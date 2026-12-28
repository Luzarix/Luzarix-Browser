//! `proxies`: the user's proxy list.

pub mod add;
pub mod check;
pub mod delete;
pub mod import;
pub mod info;
pub mod list;
pub mod rotate;
pub mod update;

use lb_rpc::CatalogEntry;

/// Methods of the group, in the order of `docs/reference/api.md`.
pub const METHODS: &[CatalogEntry] = &[
    CatalogEntry::method::<list::ProxiesList>(),
    CatalogEntry::method::<add::ProxiesAdd>(),
    CatalogEntry::method::<update::ProxiesUpdate>(),
    CatalogEntry::method::<delete::ProxiesDelete>(),
    CatalogEntry::method::<check::ProxiesCheck>(),
    CatalogEntry::method::<rotate::ProxiesRotate>(),
    CatalogEntry::method::<import::ProxiesImport>(),
];
