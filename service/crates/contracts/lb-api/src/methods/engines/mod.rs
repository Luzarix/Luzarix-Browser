//! `engines`: installed engine builds.

pub mod check_updates;
pub mod choice;
pub mod info;
pub mod install;
pub mod list;
pub mod remove;
pub mod rollout;

use lb_rpc::CatalogEntry;

/// Methods of the group, in the order of `docs/api.md`.
pub const METHODS: &[CatalogEntry] = &[
    CatalogEntry::method::<list::EnginesList>(),
    CatalogEntry::method::<install::EnginesInstall>(),
    CatalogEntry::method::<remove::EnginesRemove>(),
    CatalogEntry::method::<check_updates::EnginesCheckUpdates>(),
];
