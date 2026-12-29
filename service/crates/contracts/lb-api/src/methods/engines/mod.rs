//! `engines`: installed engine builds.

pub mod cancel_install;
pub mod check_updates;
pub mod choice;
pub mod info;
pub mod install;
pub mod install_state;
pub mod list;
pub mod remove;
pub mod rollout;

use lb_rpc::CatalogEntry;

/// Methods of the group, in the order of `docs/reference/api.md`.
pub const METHODS: &[CatalogEntry] = &[
    CatalogEntry::method::<list::EnginesList>(),
    CatalogEntry::method::<install::EnginesInstall>(),
    CatalogEntry::method::<install_state::EnginesInstallState>(),
    CatalogEntry::method::<cancel_install::EnginesCancelInstall>(),
    CatalogEntry::method::<remove::EnginesRemove>(),
    CatalogEntry::method::<check_updates::EnginesCheckUpdates>(),
];
