//! `profiles.change_exit`.

use std::sync::Arc;

use lb_api::common::selectors::ProfileAction;
use lb_api::methods::profiles::change_exit::{ProfileExit, ProfilesChangeExit};
use lb_server::{CallContext, MethodTable};

use crate::errors::{ApiResult, from_store};
use crate::ownership::check;
use crate::runtime::tor_exit;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ProfilesChangeExit, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params).await }
    });
}

async fn handle(
    service: &Service,
    context: &CallContext,
    params: ProfileAction,
) -> ApiResult<ProfileExit> {
    let id = service
        .profiles
        .resolve(&params.profile.0)
        .map_err(from_store)?;
    check(context, &service.registry.creator(&id), params.force)?;
    let exit = tor_exit::change(service, &id).await?;
    Ok(ProfileExit { exit })
}
