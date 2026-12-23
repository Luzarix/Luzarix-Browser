//! `profiles.export_preview`: the sizes an export would take, by part and by site.

use std::sync::Arc;

use lb_api::ErrorKind;
use lb_api::methods::profiles::export::ExportInclude;
use lb_api::methods::profiles::export_preview::{
    ExportPreview, ExportPreviewParams, ExportPreviewProfile, ProfilesExportPreview,
};
use lb_server::MethodTable;
use lb_transfer::export::{ProfileSource, sizes};

use crate::errors::{ApiResult, error, from_store};
use crate::service::Service;
use crate::transfer::sources::source;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ProfilesExportPreview, _, _>(move |_context, params| {
        let service = service.clone();
        async move { handle(&service, params).await }
    });
}

/// Every optional part, so the caller can add up any choice of them.
fn everything() -> ExportInclude {
    ExportInclude {
        caches: true,
        ..ExportInclude::default()
    }
}

fn measured(source: ProfileSource) -> ExportPreviewProfile {
    let sizes = sizes(&source);
    ExportPreviewProfile {
        id: source.id,
        name: source.name,
        parts: sizes.parts,
        sites: sizes.sites,
    }
}

async fn handle(service: &Arc<Service>, params: ExportPreviewParams) -> ApiResult<ExportPreview> {
    let sources = params
        .profiles
        .iter()
        .map(|selector| {
            let id = service.profiles.resolve(&selector.0).map_err(from_store)?;
            source(service, &id, &everything())
        })
        .collect::<ApiResult<Vec<_>>>()?;
    let profiles = tokio::task::spawn_blocking(move || sources.into_iter().map(measured).collect())
        .await
        .map_err(|e| error(ErrorKind::InternalError, e.to_string()))?;
    Ok(ExportPreview { profiles })
}
