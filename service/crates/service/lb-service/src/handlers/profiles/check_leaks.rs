//! `profiles.check_leaks`.

use std::sync::Arc;

use lb_api::common::selectors::ProfileTarget;
use lb_api::methods::profiles::check_leaks::{LeakReport, ProfilesCheckLeaks};
use lb_server::MethodTable;

use crate::errors::{ApiResult, from_store};
use crate::leaks;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ProfilesCheckLeaks, _, _>(move |_context, params| {
        let service = service.clone();
        async move { handle(&service, params).await }
    });
}

async fn handle(service: &Service, params: ProfileTarget) -> ApiResult<LeakReport> {
    let id = service
        .profiles
        .resolve(&params.profile.0)
        .map_err(from_store)?;
    leaks::check(service, &id).await
}
