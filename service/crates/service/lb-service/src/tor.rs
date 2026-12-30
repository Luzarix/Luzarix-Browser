//! Tells the clients how the program is connected to the Tor network (`tor.state`).

use std::sync::Arc;

use crate::service::Service;

/// Publishes every change until the service shuts down.
pub async fn run(service: Arc<Service>) {
    let mut states = service.tor.states();
    let mut shutdown = service.shutdown_requested();
    loop {
        tokio::select! {
            changed = states.changed() => {
                if changed.is_err() {
                    return;
                }
                let state = states.borrow_and_update().clone();
                service.events.publish(&state);
            }
            _ = shutdown.changed() => return,
        }
    }
}
