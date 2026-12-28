//! `script`: scripts for developers.

pub mod evaluate;

use lb_rpc::CatalogEntry;

/// Methods of the group, in the order of `docs/reference/api.md`.
pub const METHODS: &[CatalogEntry] = &[CatalogEntry::method::<evaluate::ScriptEvaluate>()];
