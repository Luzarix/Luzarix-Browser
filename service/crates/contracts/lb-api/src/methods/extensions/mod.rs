//! `extensions`: extensions of a profile.

pub mod install;
pub mod list;
pub mod remove;

use lb_rpc::CatalogEntry;

/// Methods of the group, in the order of `docs/api.md`.
pub const METHODS: &[CatalogEntry] = &[
    CatalogEntry::method::<list::ExtensionsList>(),
    CatalogEntry::method::<install::ExtensionsInstall>(),
    CatalogEntry::method::<remove::ExtensionsRemove>(),
];
