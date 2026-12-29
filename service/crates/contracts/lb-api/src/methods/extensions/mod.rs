//! `extensions`: extensions of a profile, and the packages they were installed from.

pub mod install;
pub mod library;
pub mod list;
pub mod remove;
pub mod update;

use lb_rpc::CatalogEntry;

/// Methods of the group, in the order of `docs/reference/api.md`.
pub const METHODS: &[CatalogEntry] = &[
    CatalogEntry::method::<list::ExtensionsList>(),
    CatalogEntry::method::<install::ExtensionsInstall>(),
    CatalogEntry::method::<update::ExtensionsUpdate>(),
    CatalogEntry::method::<remove::ExtensionsRemove>(),
    CatalogEntry::method::<library::ExtensionsLibraryList>(),
    CatalogEntry::method::<library::ExtensionsLibraryRemove>(),
];
