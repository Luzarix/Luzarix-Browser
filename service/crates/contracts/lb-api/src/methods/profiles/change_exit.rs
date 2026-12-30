//! `profiles.change_exit`.

use lb_profile_schema::resolved::Exit;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::selectors::ProfileAction;

lb_rpc::method!(
    /// Gives a running profile that goes through Tor another exit in the same country; what is open ends. Sites see
    /// another address from now on. Fails with `invalid_state` for a profile that does not run, `not_supported` for one
    /// that does not go through Tor (a proxy: `proxies.rotate`), `proxy_failed` when no other exit answered.
    ProfilesChangeExit, "profiles.change_exit", ProfileAction => ProfileExit
);

/// Result of `profiles.change_exit`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileExit {
    /// Where the profile leaves from now.
    pub exit: Exit,
}
