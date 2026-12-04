//! `service.settings.get`.

use lb_rpc::Empty;

use super::settings::ServiceSettings;

lb_rpc::method!(
    /// The settings of the service.
    ServiceSettingsGet, "service.settings.get", Empty => ServiceSettings
);
