//! `service`: the service itself.

pub mod info;
pub mod remote_access;
pub mod settings;
pub mod settings_get;
pub mod settings_set;
pub mod shutdown;

use lb_rpc::CatalogEntry;

/// Methods of the group, in the order of `docs/reference/api.md`.
pub const METHODS: &[CatalogEntry] = &[
    CatalogEntry::method::<info::ServiceInfo>(),
    CatalogEntry::method::<settings_get::ServiceSettingsGet>(),
    CatalogEntry::method::<settings_set::ServiceSettingsSet>(),
    CatalogEntry::method::<remote_access::ServiceRemoteAccessStatus>(),
    CatalogEntry::method::<remote_access::ServiceRemoteAccessToken>(),
    CatalogEntry::method::<remote_access::ServiceRemoteAccessReplaceToken>(),
    CatalogEntry::method::<shutdown::ServiceShutdown>(),
];
