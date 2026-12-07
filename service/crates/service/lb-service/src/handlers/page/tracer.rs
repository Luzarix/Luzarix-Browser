//! `tracer.*` and `element.*`: passed on to the profile's engine, which builds the page model and acts on elements
//! with native input (`docs/tracer.md`).

use std::sync::Arc;

use lb_api::methods::{element, tracer};
use lb_server::MethodTable;

use super::forward::forward;
use crate::service::Service;

pub(super) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    forward::<tracer::snapshot::TracerSnapshot>(table, service);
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
