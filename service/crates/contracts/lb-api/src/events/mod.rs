//! Events of `lba/1`: one module per group. A connection receives the events it listed in `session.hello`.

pub mod dialog;
pub mod download;
pub mod engine;
pub mod extension;
pub mod folder;
pub mod frames;
pub mod network;
pub mod page;
pub mod profile;
pub mod proxy;
pub mod tor;
pub mod tracer;

use lb_rpc::CatalogEntry;

use crate::methods::engines::install_state::EngineInstallState;
use crate::methods::tor::status::TorState;

/// Every event, in the order of `docs/reference/api.md`.
pub const EVENTS: &[CatalogEntry] = &[
    CatalogEntry::event::<profile::ProfileAdded>(),
    CatalogEntry::event::<profile::ProfileUpdated>(),
    CatalogEntry::event::<profile::ProfileRemoved>(),
    CatalogEntry::event::<profile::ProfileStateChanged>(),
    CatalogEntry::event::<profile::ProfileWarning>(),
    CatalogEntry::event::<profile::ProfileExportProgress>(),
    CatalogEntry::event::<profile::ProfileImportProgress>(),
    CatalogEntry::event::<folder::FoldersChanged>(),
    CatalogEntry::event::<page::PageCreated>(),
    CatalogEntry::event::<page::PageClosed>(),
    CatalogEntry::event::<page::PageCrashed>(),
    CatalogEntry::event::<page::PageNavigated>(),
    CatalogEntry::event::<page::PageLoaded>(),
    CatalogEntry::event::<page::PageTitle>(),
    CatalogEntry::event::<page::PageCursor>(),
    CatalogEntry::event::<dialog::DialogOpened>(),
    CatalogEntry::event::<download::DownloadStarted>(),
    CatalogEntry::event::<download::DownloadProgress>(),
    CatalogEntry::event::<download::DownloadFinished>(),
    CatalogEntry::event::<extension::ExtensionsChanged>(),
    CatalogEntry::event::<tracer::TracerChanged>(),
    CatalogEntry::event::<frames::FramesStats>(),
    CatalogEntry::event::<proxy::ProxyHealth>(),
    CatalogEntry::event::<proxy::ProxiesChanged>(),
    CatalogEntry::event::<TorState>(),
    CatalogEntry::event::<engine::EngineUpdateAvailable>(),
    CatalogEntry::event::<engine::EngineWithdrawn>(),
    CatalogEntry::event::<engine::EngineInstallProgress>(),
    CatalogEntry::event::<EngineInstallState>(),
    CatalogEntry::event::<network::NetworkRequest>(),
];
