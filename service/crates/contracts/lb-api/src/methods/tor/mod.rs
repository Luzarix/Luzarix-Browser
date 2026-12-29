//! `tor`: the program's own client of the Tor network, for profiles whose route goes through it (`network.tor`). It
//! connects when the first of them starts and rests when none runs.

pub mod countries;
pub mod status;

use lb_rpc::CatalogEntry;

/// Methods of the group, in the order of `docs/reference/api.md`.
pub const METHODS: &[CatalogEntry] = &[
    CatalogEntry::method::<status::TorStatus>(),
    CatalogEntry::method::<countries::TorCountries>(),
];
