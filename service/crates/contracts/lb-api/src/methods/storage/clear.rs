//! `storage.clear`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::selectors::ProfileSelector;

lb_rpc::method!(
    /// Clears kinds of site data, for every site or the given origins.
    StorageClear, "storage.clear", StorageClearParams => Count
);

/// Params of `storage.clear`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StorageClearParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// Kinds of data.
    #[schemars(length(min = 1))]
    pub types: Vec<StorageType>,
    /// Only these origins (`https://example.com`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub origins: Vec<String>,
}

/// A kind of site data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum StorageType {
    Cookies,
    LocalStorage,
    SessionStorage,
    IndexedDb,
    CacheStorage,
    ServiceWorkers,
    FileSystems,
    HttpCache,
    History,
}

/// How many items a method touched.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Count {
    /// Number of items.
    pub count: u64,
}
