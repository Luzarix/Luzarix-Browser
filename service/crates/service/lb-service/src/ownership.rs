//! Ownership: changing or stopping a profile another client created needs `force`.

use lb_api::ErrorKind;
use lb_server::CallContext;

use crate::errors::{ApiResult, error};

/// The client name without its version (`lbctl/0.1.0` → `lbctl`): upgrades of a client keep its profiles.
pub fn client_name(client: &str) -> &str {
    client.split('/').next().unwrap_or(client)
}

/// `force_required` when `creator` is another client and `force` is not set.
pub fn check(context: &CallContext, creator: &str, force: bool) -> ApiResult<()> {
    if force || client_name(creator) == client_name(&context.client) {
        return Ok(());
    }
    Err(error(
        ErrorKind::ForceRequired,
        "the profile was created by another client",
    )
    .with_detail(creator.to_string()))
}
