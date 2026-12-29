//! `tracer`: the page model (`lbt/1`) of a page.

pub mod at_point;
pub mod diff;
pub mod model;
pub mod query;
pub mod snapshot;
pub mod unwatch;
pub mod watch;

use lb_rpc::CatalogEntry;

/// Methods of the group, in the order of `docs/reference/api.md`.
pub const METHODS: &[CatalogEntry] = &[
    CatalogEntry::method::<snapshot::TracerSnapshot>(),
    CatalogEntry::method::<at_point::TracerAtPoint>(),
    CatalogEntry::method::<query::TracerQuery>(),
    CatalogEntry::method::<diff::TracerDiff>(),
    CatalogEntry::method::<watch::TracerWatch>(),
    CatalogEntry::method::<unwatch::TracerUnwatch>(),
];
