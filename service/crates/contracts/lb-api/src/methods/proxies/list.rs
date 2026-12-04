//! `proxies.list`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::info::ProxyInfo;
use crate::common::paging::Cursor;

lb_rpc::method!(
    /// A page of the proxy list.
    ProxiesList, "proxies.list", ProxyListParams => ProxyList
);

/// Params of `proxies.list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[derive(Default)]
pub struct ProxyListParams {
    /// Tags that must all be present.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// Text found in the name or host.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
    /// Continue after this position.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<Cursor>,
    /// Rows per page (100 by default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 1, max = 1000))]
    pub limit: Option<u32>,
}

/// Result of `proxies.list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProxyList {
    /// The page.
    pub proxies: Vec<ProxyInfo>,
    /// Matching proxies in all pages.
    pub total: u64,
    /// Position of the next page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<Cursor>,
}
