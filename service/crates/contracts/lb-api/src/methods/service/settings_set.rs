//! `service.settings.set`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::settings::ServiceSettings;

lb_rpc::method!(
    /// Replaces the settings of the service; returns them as stored.
    ServiceSettingsSet, "service.settings.set", SettingsSetParams => ServiceSettings
);

/// Params of `service.settings.set`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SettingsSetParams {
    /// The complete settings.
    pub settings: ServiceSettings,
}
