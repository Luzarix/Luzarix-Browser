//! What a running engine reports of itself: a child process that ended unexpectedly (a line in the service's log, and
//! `page.crashed` for every page that lost its document with a renderer; the engine starts its other processes anew by
//! itself), and warnings for the log.

use lb_api::events::page::PageCrashed;
use lb_control::host::{HostChildCrashed, HostWarning};
use lb_profile_schema::ProfileId;
use lb_rpc::Event;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::service::Service;

/// Takes the event `method` of the engine of profile `id` when it is such a report.
pub(super) fn take(service: &Service, id: &ProfileId, method: &str, params: &Value) {
    if method == HostChildCrashed::NAME {
        if let Some(crash) = read(method, params) {
            crashed(service, id, crash);
        }
    } else if method == HostWarning::NAME
        && let Some(HostWarning {
            category, message, ..
        }) = read(method, params)
    {
        tracing::warn!(profile = %id.0, category, "the engine warns: {message}");
    }
}

fn read<T: DeserializeOwned>(method: &str, params: &Value) -> Option<T> {
    serde_json::from_value(params.clone())
        .inspect_err(|problem| tracing::warn!("an unreadable {method} of an engine: {problem}"))
        .ok()
}

fn crashed(service: &Service, id: &ProfileId, crash: HostChildCrashed) {
    tracing::warn!(
        profile = %id.0,
        kind = ?crash.kind,
        exit_code = crash.exit_code,
        pages = crash.pages.len(),
        "a process of the engine ended unexpectedly"
    );
    for page in crash.pages {
        service.page_models.forget_page(id, &page.0);
        service.events.publish(&PageCrashed { profile: *id, page });
    }
}
