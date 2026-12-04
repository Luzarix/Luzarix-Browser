//! `cookies.get`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::cookie::Cookie;
use crate::common::selectors::ProfileSelector;

lb_rpc::method!(
    /// Cookies of a profile, all or those sent to the given URLs or domain.
    CookiesGet, "cookies.get", CookiesGetParams => CookieList
);

/// Params of `cookies.get`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CookiesGetParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// Only cookies sent to these URLs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub urls: Vec<String>,
    /// Only cookies of this domain and its subdomains.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
}

/// A list of cookies.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CookieList {
    /// The cookies.
    pub cookies: Vec<Cookie>,
}
