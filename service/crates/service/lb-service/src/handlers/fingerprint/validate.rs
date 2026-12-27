//! `fingerprint.validate`.

use std::sync::Arc;

use lb_api::methods::fingerprint::validate::{FingerprintValidate, ValidateParams};
use lb_profile_schema::validation::ValidationReport;
use lb_server::{CallContext, MethodTable};

use crate::errors::ApiResult;
use crate::fingerprint::{report, shell};
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<FingerprintValidate, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params) }
    });
}

fn handle(
    service: &Service,
    context: &CallContext,
    params: ValidateParams,
) -> ApiResult<ValidationReport> {
    let _ = context;
    let mut profile = shell(params.device, params.locale, params.network);
    if let Some(id) = params.profile {
        profile.id = id;
    }
    if let Some(diagnostics) = params.diagnostics {
        profile.diagnostics = diagnostics;
    }
    report(service, &profile, None, params.exit_country.as_ref())
}
