//! `cookies.import`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::cookie::CookieFormat;
use crate::common::selectors::ProfileSelector;
use crate::methods::storage::clear::Count;

lb_rpc::method!(
    /// Imports cookies from text (for moving from other browsers; profile transfer carries cookies by itself).
    CookiesImport, "cookies.import", CookiesImportParams => Count
);

/// Params of `cookies.import`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CookiesImportParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// Format of the text.
    #[serde(default)]
    pub format: CookieFormat,
    /// The text.
    #[schemars(length(min = 1, max = 4_194_304))]
    pub text: String,
}
