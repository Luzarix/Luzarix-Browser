//! Which files of a Chromium profile are data, cache or local: published with every engine version as
//! `engine/profile-files.json`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The file map of one Chromium major version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FileMap {
    /// Always `"lbx-files/1"`.
    pub format: FileMapFormat,
    /// Chromium major version the map was checked against.
    pub chromium_major: u32,
    /// Rules, first match wins. A file that no rule matches fails the engine test "no files outside the map".
    #[schemars(length(min = 1))]
    pub rules: Vec<FileRule>,
}

/// Format tag of a file map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
pub enum FileMapFormat {
    /// `lbx-files/1`.
    #[default]
    #[serde(rename = "lbx-files/1")]
    LbxFiles1,
}

/// A rule of the file map.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FileRule {
    /// Glob relative to the profile's `user-data` folder: `/` separators, `*` within a name, `**` across folders.
    pub glob: String,
    /// Class.
    pub class: FileClass,
    /// Part of a transfer.
    pub part: TransferPart,
    /// What the files are.
    pub note: String,
}

/// Class of a profile file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FileClass {
    /// Something a site can see or binds a session to: always transferred, byte for byte.
    Data,
    /// Recreated by the browser: transferred only in an exact copy.
    Cache,
    /// Of this computer only (logs, locks, crash dumps): never transferred.
    Local,
}

/// Part of a transfer a file belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TransferPart {
    /// `profile.json`.
    Passport,
    /// `state.json`.
    State,
    /// The profile's data key.
    Key,
    /// The proxy with its password.
    Proxy,
    /// Cookies, storages, service workers, site settings, open tabs, preferences.
    SiteData,
    /// History and bookmarks.
    History,
    /// Saved passwords and autofill.
    Passwords,
    /// Extensions and their data.
    Extensions,
    /// HTTP, code and GPU caches.
    Caches,
    /// Logs, locks, crash dumps.
    Local,
}
