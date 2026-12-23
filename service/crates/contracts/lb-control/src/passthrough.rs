//! The page-level groups of `lba/1` that the engine serves with the same names and types. The service checks a
//! client's call, resolves its profile selector to the profile's id and passes the call on; the engine's answer
//! and its events go back unchanged. `stream` and `automation` are not among them: the service encodes a ring of the
//! page itself, and keeps the DevTools clients' WebSockets ([`crate::cdp`]).

use lb_api::events::tracer as tracer_events;
use lb_api::events::{
    dialog, download, extension, frames as frame_events, network as network_events, page,
};
use lb_api::methods::{
    clipboard, cookies, dialogs, downloads, frames, input, network, pages, permissions, script,
    storage, tracer,
};
use lb_rpc::CatalogEntry;

/// Method groups of `lba/1` the engine serves (`element` is the service's own: [`crate::element`]).
pub const GROUPS: &[&[CatalogEntry]] = &[
    pages::METHODS,
    input::METHODS,
    clipboard::METHODS,
    tracer::METHODS,
    frames::METHODS,
    cookies::METHODS,
    storage::METHODS,
    downloads::METHODS,
    dialogs::METHODS,
    permissions::METHODS,
    network::METHODS,
    script::METHODS,
];

/// Events of `lba/1` the engine sends.
pub const EVENTS: &[CatalogEntry] = &[
    CatalogEntry::event::<page::PageCreated>(),
    CatalogEntry::event::<page::PageClosed>(),
    CatalogEntry::event::<page::PageNavigated>(),
    CatalogEntry::event::<page::PageLoaded>(),
    CatalogEntry::event::<page::PageTitle>(),
    CatalogEntry::event::<page::PageCursor>(),
    CatalogEntry::event::<dialog::DialogOpened>(),
    CatalogEntry::event::<download::DownloadStarted>(),
    CatalogEntry::event::<download::DownloadProgress>(),
    CatalogEntry::event::<download::DownloadFinished>(),
    CatalogEntry::event::<extension::ExtensionsChanged>(),
    CatalogEntry::event::<tracer_events::TracerChanged>(),
    CatalogEntry::event::<frame_events::FramesStats>(),
    CatalogEntry::event::<network_events::NetworkRequest>(),
];

/// Every passed-through method.
pub fn methods() -> impl Iterator<Item = &'static CatalogEntry> {
    GROUPS.iter().flat_map(|group| group.iter())
}
