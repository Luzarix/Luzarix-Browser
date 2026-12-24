//! `dialogs`: the dialogs pages wait for.

pub mod answer;

use lb_rpc::CatalogEntry;

/// Methods of the group, in the order of `docs/api.md`.
pub const METHODS: &[CatalogEntry] = &[CatalogEntry::method::<answer::DialogsAnswer>()];
