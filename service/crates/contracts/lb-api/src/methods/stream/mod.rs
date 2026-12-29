//! `stream`: the window as an encoded video stream.

pub mod start;
pub mod stop;

use lb_rpc::CatalogEntry;

/// Methods of the group, in the order of `docs/reference/api.md`.
pub const METHODS: &[CatalogEntry] = &[
    CatalogEntry::method::<start::StreamStart>(),
    CatalogEntry::method::<stop::StreamStop>(),
];
