//! A cookie with every attribute a site can depend on.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A cookie.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Cookie {
    /// Name.
    pub name: String,
    /// Value.
    pub value: String,
    /// Domain (a leading dot for a domain cookie).
    pub domain: String,
    /// Path.
    #[serde(default = "root")]
    pub path: String,
    /// Expiry in seconds since 1970; absent for a session cookie.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires: Option<f64>,
    /// `HttpOnly`.
    #[serde(default)]
    pub http_only: bool,
    /// `Secure`.
    #[serde(default)]
    pub secure: bool,
    /// `SameSite`.
    #[serde(default)]
    pub same_site: SameSite,
    /// Priority.
    #[serde(default)]
    pub priority: CookiePriority,
    /// Top-level site of a partitioned cookie (CHIPS).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub partition_key: Option<String>,
    /// Creation time in seconds since 1970 (kept on import: a cookie's age is a signal).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created: Option<f64>,
    /// Last access in seconds since 1970.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_access: Option<f64>,
}

fn root() -> String {
    "/".into()
}

/// `SameSite` attribute.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SameSite {
    /// Not set.
    #[default]
    Unspecified,
    /// `None`.
    NoRestriction,
    /// `Lax`.
    Lax,
    /// `Strict`.
    Strict,
}

/// Cookie priority.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum CookiePriority {
    Low,
    #[default]
    Medium,
    High,
}

/// Text formats of cookie files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CookieFormat {
    /// A JSON array of cookies (the format of common browser extensions).
    #[default]
    Json,
    /// The Netscape `cookies.txt` format.
    Netscape,
}
