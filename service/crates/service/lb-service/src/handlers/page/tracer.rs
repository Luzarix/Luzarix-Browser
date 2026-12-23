//! `tracer.*` and `element.*`: passed on to the profile's engine, which builds the page model and acts on elements
//! with native input (`docs/tracer.md`). The engine answers with the model; its text forms are made here.

use std::sync::Arc;

use lb_api::methods::tracer::snapshot::{
    SnapshotFormat, SnapshotParams, SnapshotResult, SnapshotScope, TracerSnapshot,
};
use lb_api::methods::{element, tracer};
use lb_server::MethodTable;
use lb_tracer_model::{reading, text_form};

use super::forward::{call, forward};
use crate::errors::ApiResult;
use crate::service::Service;

pub(super) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    register_snapshot(table, service);
    forward::<tracer::at_point::TracerAtPoint>(table, service);
    forward::<tracer::query::TracerQuery>(table, service);
    forward::<tracer::diff::TracerDiff>(table, service);
    forward::<tracer::watch::TracerWatch>(table, service);
    forward::<tracer::unwatch::TracerUnwatch>(table, service);
    forward::<element::click::ElementClick>(table, service);
    forward::<element::type_text::ElementType>(table, service);
    forward::<element::select::ElementSelect>(table, service);
    forward::<element::hover::ElementHover>(table, service);
    forward::<element::focus::ElementFocus>(table, service);
    forward::<element::scroll_into_view::ElementScrollIntoView>(table, service);
    forward::<element::upload::ElementUpload>(table, service);
    forward::<element::screenshot::ElementScreenshot>(table, service);
}

fn register_snapshot(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<TracerSnapshot, _, _>(move |_context, params| {
        let service = service.clone();
        async move { snapshot(&service, params).await }
    });
}

async fn snapshot(service: &Service, mut params: SnapshotParams) -> ApiResult<SnapshotResult> {
    let format = std::mem::replace(&mut params.format, SnapshotFormat::Json);
    let mut result = call::<TracerSnapshot>(service, &params).await?;
    if format == SnapshotFormat::Text {
        result.text = result.model.take().map(|model| match params.scope {
            SnapshotScope::Text => reading::format(&model),
            SnapshotScope::Interactive | SnapshotScope::Full => text_form::format(&model),
        });
    }
    Ok(result)
}
