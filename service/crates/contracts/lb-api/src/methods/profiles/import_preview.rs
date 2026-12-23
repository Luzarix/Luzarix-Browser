//! `profiles.import_preview`.

use lb_profile_schema::device::os::OsName;
use lb_profile_schema::profile::ProfileName;
use lb_profile_schema::start::ExtensionId;
use lb_profile_schema::validation::MessageKey;
use lb_profile_schema::{EngineVersion, ProfileId, Timestamp};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use super::export::TransferMode;
use crate::common::delivery::FilePath;

lb_rpc::method!(
    /// Opens and checks a transfer file without importing it: sender, contents, sizes, warnings.
    ProfilesImportPreview, "profiles.import_preview", ImportPreviewParams => ImportPreview
);

/// Params of `profiles.import_preview`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ImportPreviewParams {
    /// The `.lbprofile` file.
    pub path: FilePath,
    /// Password, for a file protected by one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
}

/// Result of `profiles.import_preview`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ImportPreview {
    /// Who signed the file.
    pub sender: Sender,
    /// When it was written.
    pub created_at: Timestamp,
    /// Hand-over or copy.
    pub mode: TransferMode,
    /// The oldest engine that may run these profiles; an older local engine is updated first.
    pub min_engine: EngineVersion,
    /// The profiles.
    pub profiles: Vec<PreviewProfile>,
    /// Things the user should know before importing.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<ImportWarning>,
}

/// The signer of a transfer file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Sender {
    /// Name the sender gave, when any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Fingerprint of the signing key, for comparing by another channel.
    pub key_fingerprint: String,
    /// A known contact.
    pub known: bool,
    /// A contact marked as trusted.
    pub trusted: bool,
    /// The key of this computer: the file was written here.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub own: bool,
}

/// One profile of a transfer file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PreviewProfile {
    /// Id.
    pub id: ProfileId,
    /// Name.
    pub name: ProfileName,
    /// Revision in the file.
    pub revision: u64,
    /// Revision of the same profile already here, when it exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub existing_revision: Option<u64>,
    /// OS of its model.
    pub os: OsName,
    /// Sizes of the parts.
    pub parts: BTreeMap<String, u64>,
    /// Sizes of site data by site.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sites: BTreeMap<String, u64>,
    /// Extensions it carries (off until confirmed).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extensions: Vec<ExtensionId>,
}

/// A warning of an import.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ImportWarning {
    /// Profile it concerns, when one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<ProfileId>,
    /// Key of the message in the message catalogues (`import.proxy_country_differs`).
    pub message_key: MessageKey,
    /// Values for the message's placeholders.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub args: BTreeMap<String, String>,
}
