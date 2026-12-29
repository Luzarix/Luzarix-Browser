//! `network`: the network log and rules of a profile (in the network process, no CDP).

pub mod log_subscribe;
pub mod rules_set;

use lb_rpc::CatalogEntry;

/// Methods of the group, in the order of `docs/reference/api.md`.
pub const METHODS: &[CatalogEntry] = &[
    CatalogEntry::method::<log_subscribe::NetworkLogSubscribe>(),
    CatalogEntry::method::<rules_set::NetworkRulesSet>(),
];
