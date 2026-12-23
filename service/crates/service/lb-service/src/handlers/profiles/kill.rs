//! `profiles.kill`: ends the host at once.

use std::sync::Arc;

use lb_api::methods::profiles::info::ProfileInfo;
use lb_api::methods::profiles::kill::ProfilesKill;
use lb_server::{CallContext, MethodTable};

use lb_api::common::selectors::ProfileAction;

use crate::convert::profile_info;
use crate::errors::{ApiResult, from_store};
use crate::ownership::check;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ProfilesKill, _, _>(move |context, params| {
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
    service.pointers.forget(&id);
    service.page_models.forget(&id);
    if let Some(mut exited) = service.runtime.kill(&id) {
        let _ = exited.wait_for(|done| *done).await;
    }
    let (profile, state) = service.profiles.get(&id).map_err(from_store)?;
    Ok(profile_info(service, profile, state))
}
