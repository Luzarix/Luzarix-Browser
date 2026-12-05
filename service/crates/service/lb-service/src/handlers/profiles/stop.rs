//! `profiles.stop`: closes the context with a flush, asks the host to exit, kills it after the timeout.

use std::sync::Arc;

use lb_api::methods::profiles::info::ProfileInfo;
use lb_api::methods::profiles::stop::ProfilesStop;
use lb_server::{CallContext, MethodTable};

use std::time::Duration;

use lb_api::methods::profiles::stop::ProfileStopParams;
use lb_control::contexts::{ContextCloseParams, ContextsClose};
use lb_control::host::{HostShutdown, ShutdownParams};

use crate::convert::profile_info;
use crate::errors::{ApiResult, from_store};
use crate::ownership::check;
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
    let timeout_ms = params.timeout_ms.unwrap_or(30_000);
    service.pointers.forget(&id);
    if let Some((link, mut exited)) = service.runtime.request_stop(&id) {
        if let Some(link) = link {
            crate::transfer::continuity::save_digest(service, &id, &link).await;
            let _ = link
                .call::<ContextsClose>(&ContextCloseParams {
                    profile: id,
                    flush: true,
                })
                .await;
            let _ = link
                .call::<HostShutdown>(&ShutdownParams { timeout_ms })
                .await;
        }
        let wait = exited.wait_for(|done| *done);
        let late = tokio::time::timeout(Duration::from_millis(u64::from(timeout_ms)), wait)
            .await
            .is_err();
        if late && let Some(mut killed) = service.runtime.kill(&id) {
            let _ = killed.wait_for(|done| *done).await;
        }
    }
    let (profile, state) = service.profiles.get(&id).map_err(from_store)?;
    Ok(profile_info(service, profile, state))
}
