//! `proxies.import`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::info::ProxyInfo;

lb_rpc::method!(
    /// Adds proxies from text: one per line, `protocol://user:pass@host:port` or `host:port:user:pass`.
    ProxiesImport, "proxies.import", ProxyImportParams => ProxyImportResult
);

/// Params of `proxies.import`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProxyImportParams {
    /// The lines.
    #[schemars(length(min = 1, max = 4_194_304))]
    pub text: String,
    /// Protocol of lines without one (`host:port:user:pass`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_protocol: Option<super::info::ProxyProtocol>,
    /// Tags of every added proxy.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

/// Result of `proxies.import`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProxyImportResult {
    /// Added proxies.
    pub added: Vec<ProxyInfo>,
    /// Lines that were not proxies.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skipped: Vec<SkippedLine>,
}

/// A line that was not imported.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SkippedLine {
    /// Line number, from 1.
    pub line: u32,
    /// Why.
    pub reason: String,
}
