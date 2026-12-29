//! `clipboard`: the profile's own clipboard.

pub mod content;
pub mod get;
pub mod set;

use lb_rpc::CatalogEntry;

/// Methods of the group, in the order of `docs/reference/api.md`.
pub const METHODS: &[CatalogEntry] = &[
    CatalogEntry::method::<get::ClipboardGet>(),
    CatalogEntry::method::<set::ClipboardSet>(),
];
