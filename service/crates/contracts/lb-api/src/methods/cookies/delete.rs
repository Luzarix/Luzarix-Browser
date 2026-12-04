//! `cookies.delete`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::selectors::ProfileSelector;
use crate::methods::storage::clear::Count;

lb_rpc::method!(
    /// Deletes the cookies matching every given filter; without filters, all of them.
    CookiesDelete, "cookies.delete", CookiesDeleteParams => Count
);

/// Params of `cookies.delete`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CookiesDeleteParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// Name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Domain and its subdomains.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    /// Path.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}
