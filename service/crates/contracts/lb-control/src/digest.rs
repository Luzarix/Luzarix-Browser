//! The continuity digest: what a site can recognise a profile by, as hashes and shapes without values. Taken at
//! export and again at the recipient's first start; equal digests mean the profile moved completely.

use std::collections::BTreeMap;

use lb_api::methods::cookies::cookie::{CookiePriority, SameSite};
use lb_api::methods::storage::clear::StorageType;
use lb_profile_schema::{CatalogRef, EngineVersion};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// SHA-256, 64 lowercase hex digits.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct Sha256Hex(#[schemars(regex(pattern = r"^[0-9a-f]{64}$"))] pub String);

/// The continuity digest of a profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContinuityDigest {
    /// Engine that took it.
    pub engine: EngineVersion,
    /// Hash of each signal group of the parity set (`navigator`, `screen`, `webgl`, `audio`, …).
    pub surfaces: BTreeMap<String, Sha256Hex>,
    /// Every cookie, without its value.
    pub cookies: Vec<CookieShape>,
    /// Stored data per origin.
    pub storage: BTreeMap<String, StorageShape>,
    /// Hash of the site settings (permissions, remembered Client Hints).
    pub site_settings: Sha256Hex,
    /// What the browser remembers of the connections to sites, as its files hold it: a site sees it in the first
    /// request (HTTPS at once, HTTP/3). Empty in digests of engines before it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub connections: Vec<ConnectionMemory>,
    /// Catalogue sets of the model.
    pub catalog: Vec<CatalogRef>,
}

/// One remembered fact about the connections to a site.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ConnectionMemory {
    /// What is remembered.
    pub kind: ConnectionMemoryKind,
    /// Hash over the site and the fact; names no host.
    pub id: Sha256Hex,
    /// Expiry, seconds since 1970, rounded down to the minute.
    pub expires_minute: i64,
}

/// Kinds of remembered connection facts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionMemoryKind {
    /// HTTPS only (HSTS).
    StrictTransport,
    /// Another protocol or address of the site (Alt-Svc), HTTP/3 above all.
    AlternativeService,
}

/// A cookie without its value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CookieShape {
    /// Domain.
    pub domain: String,
    /// Name.
    pub name: String,
    /// Path.
    pub path: String,
    /// Partition (CHIPS).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub partition_key: Option<String>,
    /// A session cookie (no expiry).
    pub session: bool,
    /// Expiry, seconds since 1970, rounded down to the minute.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_minute: Option<i64>,
    /// Creation, seconds since 1970.
    pub created: i64,
    /// `HttpOnly`.
    pub http_only: bool,
    /// `Secure`.
    pub secure: bool,
    /// `SameSite`.
    pub same_site: SameSite,
    /// Priority.
    pub priority: CookiePriority,
}

/// Stored data of one origin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StorageShape {
    /// Kinds of storage present.
    pub kinds: Vec<StorageType>,
    /// Hash over what is there: every Local Storage and every storage bucket with IndexedDB, each partition (storage
    /// of the origin embedded in another site) of its own; nothing of the contents.
    pub keys: Sha256Hex,
}
