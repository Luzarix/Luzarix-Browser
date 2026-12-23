//! `service.settings.set`.

use std::sync::Arc;

use lb_api::local_only::refused;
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
        async move { handle(&service, &context, params).await }
    });
}

async fn handle(
    service: &Service,
    context: &CallContext,
    params: SettingsSetParams,
) -> ApiResult<ServiceSettings> {
    let settings = params.settings;
    crate::remote_access::check(&settings.remote_access)?;
    let network = context.access.is_network();
    let before = service.change_settings(settings.clone(), |before| match network {
        true => keeps_what_is_local(before, &settings),
        false => Ok(()),
    })?;
    if settings.remote_access != before.remote_access {
        crate::remote_access::apply(service).await;
    }
    if settings.widevine != before.widevine {
        service.widevine.wake();
    }
    if settings.translation_models != before.translation_models {
        service.translation_models.wake();
    }
    Ok(settings)
}

/// A network client may not open the service wider than the user did, nor name a file of this computer.
fn keeps_what_is_local(before: &ServiceSettings, after: &ServiceSettings) -> ApiResult<()> {
    if after.remote_access != before.remote_access {
        return Err(refused(
            "service.settings.set of `remote_access`",
            "the network does not decide who may come from it",
        ));
    }
    if after.geoip_database != before.geoip_database {
        return Err(refused(
            "service.settings.set of `geoip_database`",
            "it takes a path on that computer",
        ));
    }
    Ok(())
}
