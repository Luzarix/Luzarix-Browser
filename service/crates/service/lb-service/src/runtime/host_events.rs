//! The events of a running engine: to the clients of the API, to the profile's DevTools clients, and to the service's own
//! bookkeeping.

use std::sync::Arc;

use lb_engine_link::EngineEvent;
use lb_profile_schema::ProfileId;
use tokio::sync::mpsc;

use super::host_reports;
use super::stop::{PATIENCE_MS, stop};
use crate::service::Service;

/// Hands one event of the engine of profile `id` to whom it concerns.
pub(super) fn publish(service: &Service, id: &ProfileId, event: EngineEvent) {
    host_reports::take(service, id, &event.method, &event.params);
    crate::extensions::observe(service, &event);
    if event.method.starts_with("cdp.") {
        service.cdp.deliver(&event.method, event.params);
    } else if !event.method.starts_with("host.") {
        service.events.publish_raw(&event.method, event.params);
    }
}

/// Publishes the host's events; `host.windows_closed` (the user closed the profile's last window) stops the profile,
/// a page with another document has no models to continue from.
pub(super) fn forward(
    service: Arc<Service>,
    id: ProfileId,
    mut events: mpsc::Receiver<EngineEvent>,
) {
    tokio::spawn(async move {
        while let Some(event) = events.recv().await {
            if event.method == "host.windows_closed" {
                let service = service.clone();
                tokio::spawn(async move { stop(&service, &id, PATIENCE_MS).await });
            }
            if matches!(event.method.as_str(), "page.navigated" | "page.closed") {
                let page = event.params["page"].as_str().unwrap_or_default();
                service.page_models.forget_page(&id, page);
            }
            publish(&service, &id, event);
        }
    });
}
