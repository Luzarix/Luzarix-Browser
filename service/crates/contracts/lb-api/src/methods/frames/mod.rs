//! `frames`: the window's frames for an embedding application on this computer.

pub mod close;
pub mod open;

use lb_rpc::CatalogEntry;

/// Methods of the group, in the order of `docs/reference/api.md`.
pub const METHODS: &[CatalogEntry] = &[
    CatalogEntry::method::<open::FramesOpen>(),
    CatalogEntry::method::<close::FramesClose>(),
];
