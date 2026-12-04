//! `profiles.get`.

use super::info::ProfileInfo;
use crate::common::selectors::ProfileTarget;

lb_rpc::method!(
    /// One profile with its state and run status.
    ProfilesGet, "profiles.get", ProfileTarget => ProfileInfo
);
