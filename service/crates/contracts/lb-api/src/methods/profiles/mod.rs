//! `profiles`: the user's profiles.

pub mod change_exit;
pub mod check_leaks;
pub mod clone;
pub mod create;
pub mod delete;
pub mod export;
pub mod export_preview;
pub mod get;
pub mod import;
pub mod import_preview;
pub mod info;
pub mod kill;
pub mod list;
pub mod meta;
pub mod reclaim;
pub mod start;
pub mod stop;
pub mod update;

use lb_rpc::CatalogEntry;

/// Methods of the group, in the order of `docs/reference/api.md`.
pub const METHODS: &[CatalogEntry] = &[
    CatalogEntry::method::<list::ProfilesList>(),
    CatalogEntry::method::<get::ProfilesGet>(),
    CatalogEntry::method::<create::ProfilesCreate>(),
    CatalogEntry::method::<update::ProfilesUpdate>(),
    CatalogEntry::method::<delete::ProfilesDelete>(),
    CatalogEntry::method::<clone::ProfilesClone>(),
    CatalogEntry::method::<export_preview::ProfilesExportPreview>(),
    CatalogEntry::method::<export::ProfilesExport>(),
    CatalogEntry::method::<import_preview::ProfilesImportPreview>(),
    CatalogEntry::method::<import::ProfilesImport>(),
    CatalogEntry::method::<reclaim::ProfilesReclaim>(),
    CatalogEntry::method::<start::ProfilesStart>(),
    CatalogEntry::method::<stop::ProfilesStop>(),
    CatalogEntry::method::<kill::ProfilesKill>(),
    CatalogEntry::method::<check_leaks::ProfilesCheckLeaks>(),
    CatalogEntry::method::<change_exit::ProfilesChangeExit>(),
];
