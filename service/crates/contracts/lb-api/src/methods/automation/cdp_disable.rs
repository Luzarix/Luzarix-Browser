//! `automation.cdp.disable`.

use lb_rpc::Empty;

use crate::common::selectors::ProfileTarget;

lb_rpc::method!(
    /// Closes the CDP endpoint of a profile.
    AutomationCdpDisable, "automation.cdp.disable", ProfileTarget => Empty
);
