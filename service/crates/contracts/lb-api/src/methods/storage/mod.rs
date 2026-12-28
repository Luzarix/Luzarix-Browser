//! `storage`: site data of a profile.

pub mod clear;

use lb_rpc::CatalogEntry;

/// Methods of the group, in the order of `docs/reference/api.md`.
pub const METHODS: &[CatalogEntry] = &[CatalogEntry::method::<clear::StorageClear>()];
