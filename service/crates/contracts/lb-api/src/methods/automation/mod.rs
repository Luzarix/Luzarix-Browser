//! `automation`: the opt-in CDP endpoint.

pub mod cdp_disable;
pub mod cdp_enable;

use lb_rpc::CatalogEntry;

/// Methods of the group, in the order of `docs/reference/api.md`.
pub const METHODS: &[CatalogEntry] = &[
    CatalogEntry::method::<cdp_enable::AutomationCdpEnable>(),
    CatalogEntry::method::<cdp_disable::AutomationCdpDisable>(),
];
