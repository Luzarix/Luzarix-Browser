//! `profiles.delete`.

use lb_rpc::Empty;

use crate::common::selectors::ProfileAction;

lb_rpc::method!(
    /// Deletes a profile and its data; a running profile is stopped first.
    ProfilesDelete, "profiles.delete", ProfileAction => Empty
);
