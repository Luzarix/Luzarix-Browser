//! `permissions`: site permissions of a profile.

pub mod set;

use lb_rpc::CatalogEntry;

/// Methods of the group, in the order of `docs/api.md`.
pub const METHODS: &[CatalogEntry] = &[CatalogEntry::method::<set::PermissionsSet>()];
