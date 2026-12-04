//! `profiles.reclaim`.

use super::info::ProfileInfo;
use crate::common::selectors::ProfileAction;

lb_rpc::method!(
    /// Takes back a profile handed over to another user: it may start here again.
    ProfilesReclaim, "profiles.reclaim", ProfileAction => ProfileInfo
);
