//! `service.settings.set`.

use std::sync::Arc;

use lb_api::methods::service::settings::ServiceSettings;
use lb_api::methods::service::settings_set::ServiceSettingsSet;
use lb_api::methods::service::settings_set::SettingsSetParams;
use lb_server::{CallContext, MethodTable};

use crate::errors::ApiResult;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ServiceSettingsSet, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params) }
    });
}

fn handle(
    service: &Service,
    context: &CallContext,
    params: SettingsSetParams,
) -> ApiResult<ServiceSettings> {
    let _ = context;
    let widevine = service.settings().widevine;
    let settings = service.set_settings(params.settings)?;
    if settings.widevine != widevine {
        service.widevine.wake();
    }
    Ok(settings)
}
