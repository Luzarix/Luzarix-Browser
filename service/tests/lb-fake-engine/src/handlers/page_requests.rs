//! The `network.request` events of the pages' documents.

use serde_json::{Value, json};

/// A page of this address has a service worker, which asks for the page's document as well.
const SERVICE_WORKER_MARK: &str = "with-service-worker";

/// The `network.request` events of a page's document: the page's own and, at an address with the mark, its service
/// worker's.
pub(super) fn document_requests(profile: &str, page: &str, url: &str) -> Vec<(String, Value)> {
    let own = document_request(profile, page, url);
    if !url.contains(SERVICE_WORKER_MARK) {
        return vec![own];
    }
    let (name, mut asked) = document_request(profile, page, url);
    if let Some(event) = asked.as_object_mut() {
        event.remove("page");
        event.insert(
            "worker".into(),
            json!({"kind": "service", "url": format!("{url}/sw.js")}),
        );
    }
    vec![(name, asked), own]
}

/// The `network.request` event of a page's document (the fake engine's clock is a fixed instant).
fn document_request(profile: &str, page: &str, url: &str) -> (String, Value) {
    let event = json!({
        "profile": profile, "page": page, "url": url, "method": "GET", "status": 200,
        "resource_type": "document", "started_at": "2026-12-07T00:00:00Z", "duration_ms": 12,
    });
    ("network.request".into(), event)
}
