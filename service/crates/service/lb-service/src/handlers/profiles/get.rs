//! `profiles.get`.

use std::sync::Arc;

use lb_api::common::selectors::ProfileTarget;
use lb_api::methods::profiles::get::ProfilesGet;
use lb_api::methods::profiles::info::ProfileInfo;
use lb_server::{CallContext, MethodTable};

use crate::convert::profile_info;
use crate::errors::from_store;

use crate::errors::ApiResult;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ProfilesGet, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params) }
    });
}

fn handle(
    service: &Service,
    context: &CallContext,
    params: ProfileTarget,
) -> ApiResult<ProfileInfo> {
    let _ = context;
    let id = service
        .profiles
        .resolve(&params.profile.0)
        .map_err(from_store)?;
    let (profile, state) = service.profiles.get(&id).map_err(from_store)?;
    Ok(profile_info(service, profile, state))
}
