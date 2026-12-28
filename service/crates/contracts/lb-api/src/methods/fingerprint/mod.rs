//! `fingerprint`: generating and checking device models.

pub mod catalog_list;
pub mod generate;
pub mod validate;

use lb_rpc::CatalogEntry;

/// Methods of the group, in the order of `docs/reference/api.md`.
pub const METHODS: &[CatalogEntry] = &[
    CatalogEntry::method::<generate::FingerprintGenerate>(),
    CatalogEntry::method::<validate::FingerprintValidate>(),
    CatalogEntry::method::<catalog_list::FingerprintCatalogList>(),
];
