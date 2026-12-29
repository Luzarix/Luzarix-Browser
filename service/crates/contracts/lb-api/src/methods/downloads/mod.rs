//! `downloads`: files a profile downloads.

pub mod cancel;
pub mod info;
pub mod list;
pub mod set_dir;

use lb_rpc::CatalogEntry;

/// Methods of the group, in the order of `docs/reference/api.md`.
pub const METHODS: &[CatalogEntry] = &[
    CatalogEntry::method::<list::DownloadsList>(),
    CatalogEntry::method::<set_dir::DownloadsSetDir>(),
    CatalogEntry::method::<cancel::DownloadsCancel>(),
];
