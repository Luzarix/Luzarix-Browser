//! `tracer.*`: snapshots and their changes are answered from page models ([`super::snapshots`]), the rest is passed on
//! to the profile's engine (`docs/reference/tracer.md`).

use std::sync::Arc;

use lb_api::methods::tracer;
use lb_server::MethodTable;

use super::forward::forward;
use super::snapshots;
use crate::service::Service;

pub(super) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let s = service.clone();
    table.register::<tracer::snapshot::TracerSnapshot, _, _>(move |_, params| {
        snapshots::snapshot(s.clone(), params)
    });
    let s = service.clone();
    table.register::<tracer::diff::TracerDiff, _, _>(move |_, params| {
        snapshots::diff(s.clone(), params)
    });
    forward::<tracer::at_point::TracerAtPoint>(table, service);
    forward::<tracer::query::TracerQuery>(table, service);
    forward::<tracer::watch::TracerWatch>(table, service);
    forward::<tracer::unwatch::TracerUnwatch>(table, service);
}
