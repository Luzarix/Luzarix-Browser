//! `profiles.start`: returns once `starting`; `profile.state` follows.

use std::sync::Arc;

use lb_api::methods::profiles::info::ProfileInfo;
use lb_api::methods::profiles::start::ProfilesStart;
use lb_server::{CallContext, MethodTable};

use lb_api::methods::profiles::start::ProfileStartParams;

use crate::convert::profile_info;
use crate::errors::{ApiResult, from_store};
use crate::runtime::{StartRequest, start};
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ProfilesStart, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params).await }
    });
}

async fn handle(
    service: &Arc<Service>,
    context: &CallContext,
    params: ProfileStartParams,
) -> ApiResult<ProfileInfo> {
    let id = service
        .profiles
        .resolve(&params.profile.0)
        .map_err(from_store)?;
    let engine = params
        .engine
        .unwrap_or_else(|| service.settings().default_engine);
    start(
        service,
        id,
        StartRequest {
            window_mode: params.window_mode,
            engine,
            client: context.client.clone(),
        },
    )?;
    let (profile, state) = service.profiles.get(&id).map_err(from_store)?;
    Ok(profile_info(service, profile, state))
}
