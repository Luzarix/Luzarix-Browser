//! `profiles.delete`.

use std::sync::Arc;

use lb_api::ErrorKind;
use lb_api::common::selectors::ProfileAction;
use lb_api::events::profile::ProfileRemoved;
use lb_api::methods::profiles::delete::ProfilesDelete;
use lb_rpc::Empty;
use lb_server::{CallContext, MethodTable};

use crate::convert::is_active;
use crate::errors::{error, from_store};
use crate::ownership::check;

use crate::errors::ApiResult;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ProfilesDelete, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params).await }
    });
}

async fn handle(
    service: &Arc<Service>,
    context: &CallContext,
    params: ProfileAction,
) -> ApiResult<Empty> {
    let id = service
        .profiles
        .resolve(&params.profile.0)
        .map_err(from_store)?;
    check(context, &service.registry.creator(&id), params.force)?;
    if is_active(service.registry.status(&id)) {
        return Err(error(
            ErrorKind::InvalidState,
            "stop the profile before deleting it",
        ));
    }
    let store = service.clone();
    tokio::task::spawn_blocking(move || store.profiles.delete(&id))
        .await
        .map_err(|problem| error(ErrorKind::InternalError, problem.to_string()))?
        .map_err(from_store)?;
    service
        .secrets
        .remove_profile_key(&id)
        .map_err(from_store)?;
    service
        .registry
        .set_creator(&id, None)
        .map_err(from_store)?;
    service.events.publish(&ProfileRemoved {
        id,
        by: Some(context.client.clone()),
    });
    Ok(Empty {})
}
