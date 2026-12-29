//! `fingerprint.generate`.

use std::sync::Arc;

use lb_api::ErrorKind;
use lb_api::methods::fingerprint::generate::{
    FingerprintGenerate, FingerprintRequest, GeneratedFingerprint,
};
use lb_profile_schema::network::{Network, Route, TorRoute};
use lb_server::{CallContext, MethodTable};

use crate::errors::{ApiResult, error};
use crate::fingerprint::{generate_distinct, report, shell};
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<FingerprintGenerate, _, _>(move |context, params| {
        let service = service.clone();
        async move {
            crate::own_gpu::known(&service).await;
            handle(&service, &context, params)
        }
    });
}

fn handle(
    service: &Service,
    context: &CallContext,
    request: FingerprintRequest,
) -> ApiResult<GeneratedFingerprint> {
    let _ = context;
    let route = match (request.proxy, request.tor) {
        (Some(_), true) => return Err(error(ErrorKind::InvalidParams, "a proxy and Tor at once")),
        (None, true) => Route::Tor(TorRoute::default()),
        (proxy, false) => Route::through(proxy),
    };
    let generated = generate_distinct(service, &request, &route)?;
    let network = Network {
        route,
        ..Default::default()
    };
    let profile = shell(generated.device.clone(), None, Some(network));
    let report = report(service, &profile, None, request.country.as_ref())?;
    Ok(GeneratedFingerprint {
        device: generated.device,
        noise: generated.noise,
        report,
    })
}
