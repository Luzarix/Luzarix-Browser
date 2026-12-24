//! `extensions.*`: extensions of a profile, running or not, and the library of packages.

mod install;
mod library;
mod list;
mod remove;
mod update;

use std::sync::Arc;

use lb_api::common::selectors::ProfileSelector;
use lb_profile_schema::ProfileId;
use lb_server::{CallContext, MethodTable};

use crate::errors::{ApiResult, from_store};
use crate::ownership::check;
use crate::service::Service;

pub(super) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    list::register(table, service);
    install::register(table, service);
    update::register(table, service);
    remove::register(table, service);
    library::register(table, service);
}

/// The profile a client may change.
fn owned(
    service: &Service,
    context: &CallContext,
    profile: &ProfileSelector,
    force: bool,
) -> ApiResult<ProfileId> {
    let id = service.profiles.resolve(&profile.0).map_err(from_store)?;
    check(context, &service.registry.creator(&id), force)?;
    Ok(id)
}
