//! `permissions.set`.

use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::selectors::ProfileSelector;

lb_rpc::method!(
    /// Sets a permission of an origin, as the user would in the site settings.
    PermissionsSet, "permissions.set", PermissionSetParams => Empty
);

/// Params of `permissions.set`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PermissionSetParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// Origin (`https://example.com`).
    pub origin: String,
    /// Permission.
    pub name: PermissionName,
    /// State.
    pub state: PermissionState,
}

/// A permission.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum PermissionName {
    Geolocation,
    Notifications,
    Camera,
    Microphone,
    ClipboardRead,
    ClipboardWrite,
    Midi,
    BackgroundSync,
    LocalFonts,
    WindowManagement,
    StorageAccess,
}

/// State of a permission.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum PermissionState {
    Granted,
    Denied,
    Prompt,
}
