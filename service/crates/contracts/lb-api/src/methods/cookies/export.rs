//! `cookies.export`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::cookie::CookieFormat;
use crate::common::delivery::{BlobResult, Delivery};
use crate::common::selectors::ProfileSelector;

lb_rpc::method!(
    /// Exports all cookies of a profile as text.
    CookiesExport, "cookies.export", CookiesExportParams => BlobResult
);

/// Params of `cookies.export`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CookiesExportParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// Format.
    #[serde(default)]
    pub format: CookieFormat,
    /// Inline (plain text in `data`) or to a file.
    #[serde(default)]
    pub to: Delivery,
}
