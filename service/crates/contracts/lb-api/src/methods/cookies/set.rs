//! `cookies.set`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::cookie::Cookie;
use crate::common::selectors::ProfileSelector;
use crate::methods::storage::clear::Count;

lb_rpc::method!(
    /// Sets cookies (replacing those with the same name, domain, path and partition).
    CookiesSet, "cookies.set", CookiesSetParams => Count
);

/// Params of `cookies.set`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CookiesSetParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The cookies.
    #[schemars(length(min = 1))]
    pub cookies: Vec<Cookie>,
}
