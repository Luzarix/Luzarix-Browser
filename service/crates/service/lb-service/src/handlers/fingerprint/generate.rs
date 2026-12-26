//! `fingerprint.generate`.

use std::sync::Arc;

use lb_api::methods::fingerprint::generate::{
    FingerprintGenerate, FingerprintRequest, GeneratedFingerprint,
};
use lb_profile_schema::network::Network;
use lb_server::{CallContext, MethodTable};

use crate::errors::ApiResult;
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
    let generated = generate_distinct(service, &request, request.proxy.as_ref())?;
    let network = Network {
        proxy: request.proxy,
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
