//! `profiles.reclaim`: a profile handed over to another user may start here again.

use std::sync::Arc;

use lb_api::common::selectors::ProfileAction;
use lb_api::methods::profiles::info::ProfileInfo;
use lb_api::methods::profiles::reclaim::ProfilesReclaim;
use lb_server::{CallContext, MethodTable};

use crate::convert::profile_info;
use crate::errors::{ApiResult, from_store};
use crate::ownership::check;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ProfilesReclaim, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params).await }
    });
}

async fn handle(
    service: &Arc<Service>,
    context: &CallContext,
    params: ProfileAction,
) -> ApiResult<ProfileInfo> {
    let id = service
        .profiles
        .resolve(&params.profile.0)
        .map_err(from_store)?;
    check(context, &service.registry.creator(&id), params.force)?;
    let (_, mut state) = service.profiles.get(&id).map_err(from_store)?;
    if state.transferred.take().is_some() {
        service
            .profiles
            .write_state(&mut state)
            .map_err(from_store)?;
    }
    let (profile, state) = service.profiles.get(&id).map_err(from_store)?;
    Ok(profile_info(service, profile, state))
}
