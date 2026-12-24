//! What a context needs besides its model: the network route, the data key, folders and start settings.

use std::borrow::Cow;
use std::fmt;
use std::net::SocketAddr;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use lb_profile_schema::network::ContentBlocking;
use lb_profile_schema::start::{ExtensionId, StartUrl, WindowMode};
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

use crate::extensions::ExtensionChanges;

/// The profile's route through the service's gateway. The engine opens sockets to this address only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NetworkRoute {
    /// Gateway endpoint on 127.0.0.1 (SOCKS5, TCP and UDP ASSOCIATE).
    pub gateway: SocketAddr,
    /// SOCKS5 user name that names the profile's route.
    pub token: String,
}

/// The profile's data key: 32 bytes that encrypt cookies, passwords and the other encrypted fields of the
/// profile. Never logged: `Debug` prints `DataKey(..)`.
#[derive(Clone, PartialEq, Eq)]
pub struct DataKey(pub [u8; 32]);

impl fmt::Debug for DataKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataKey(..)")
    }
}

impl Serialize for DataKey {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&STANDARD.encode(self.0))
    }
}

impl<'de> Deserialize<'de> for DataKey {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        let bytes = STANDARD.decode(text).map_err(de::Error::custom)?;
        let key: [u8; 32] = bytes
            .try_into()
            .map_err(|_| de::Error::custom("a data key has 32 bytes"))?;
        Ok(Self(key))
    }
}

impl JsonSchema for DataKey {
    fn schema_name() -> Cow<'static, str> {
        "DataKey".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "description": "32 bytes, base64 (standard alphabet, padded). A secret.",
            "type": "string",
            "pattern": "^[A-Za-z0-9+/]{43}=$"
        })
    }
}

/// Folders of a context.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContextPaths {
    /// The profile's `user-data` folder.
    pub user_data: String,
    /// Folder for downloads saved without asking.
    pub downloads: String,
}

/// Start settings of a context.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContextSettings {
    /// Window mode of this run.
    pub window_mode: WindowMode,
    /// Restore tabs and keep session cookies across stops.
    pub restore_session: bool,
    /// Pages to open after the restored tabs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub urls: Vec<StartUrl>,
    /// The extensions that are on; every other installed one is switched off before any of its code runs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extensions: Vec<ExtensionId>,
    /// What was changed about the extensions while the profile was closed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extension_changes: Option<ExtensionChanges>,
    /// Content the engine does not load.
    #[serde(default)]
    pub blocking: ContentBlocking,
    /// The clipboard its pages see: the computer's (visible windows) or the profile's own (offscreen).
    #[serde(default)]
    pub system_clipboard: bool,
}
