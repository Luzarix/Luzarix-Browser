//! `profiles.kill`.

use super::info::ProfileInfo;
use crate::common::selectors::ProfileAction;

lb_rpc::method!(
    /// Ends a profile's engine at once (data written since the last flush may be lost).
    ProfilesKill, "profiles.kill", ProfileAction => ProfileInfo
);
