//! `profiles.stop`: closes the context with a flush, asks the host to exit, kills it after the timeout.

use std::sync::Arc;

use lb_api::methods::profiles::info::ProfileInfo;
use lb_api::methods::profiles::stop::{ProfileStopParams, ProfilesStop};
use lb_server::{CallContext, MethodTable};

use crate::convert::profile_info;
use crate::errors::{ApiResult, from_store};
use crate::ownership::check;
use crate::runtime::stop::{self, PATIENCE_MS};
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ProfilesStop, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params).await }
    });
}

async fn handle(
    service: &Arc<Service>,
    context: &CallContext,
    params: ProfileStopParams,
) -> ApiResult<ProfileInfo> {
    let id = service
        .profiles
        .resolve(&params.profile.0)
        .map_err(from_store)?;
    check(context, &service.registry.creator(&id), params.force)?;
    stop::stop(service, &id, params.timeout_ms.unwrap_or(PATIENCE_MS)).await;
    let (profile, state) = service.profiles.get(&id).map_err(from_store)?;
    Ok(profile_info(service, profile, state))
}
