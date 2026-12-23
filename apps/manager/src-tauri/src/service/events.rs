//! The service's events to the window, for the life of the application: a second connection that lists the events
//! the window needs, connecting again (and starting `lbd`) whenever it ends.
//!
//! - `lbd-link` — `{connected, service}` when the connection comes or goes; the window reloads its lists on `true`.
//! - `lbd-events` — `[{method, params}]`: the `lba/1` events as they are, gathered for a moment so that a thousand
//!   profiles created at once reach the window as a few batches, not a thousand renders.

use std::time::Duration;

use lb_api_client::ApiClient;
use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, Emitter};
use tokio::time::{Instant, sleep, timeout_at};

use super::CLIENT;
use crate::program::older_service;

/// Name of the link event.
pub const EVENT_LINK: &str = "lbd-link";
/// Name of the event batch.
pub const EVENT_BATCH: &str = "lbd-events";

const EVENTS: [&str; 3] = ["profile.*", "proxy.*", "engine.*"];
const RETRY: Duration = Duration::from_secs(2);
const BATCH_WINDOW: Duration = Duration::from_millis(120);
const BATCH_MAX: usize = 2000;

/// One `lba/1` event.
#[derive(Debug, Clone, Serialize)]
pub struct Notice {
    /// Its name (`profile.state`).
    pub method: String,
    /// Its payload.
    pub params: Value,
}

#[derive(Debug, Clone, Serialize)]
struct Link {
    connected: bool,
    service: Option<String>,
}

/// Follows the service in the background.
pub fn listen(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        // Unknown at first, so that the first failure is reported too.
        let mut connected = None;
        loop {
            if let Ok(client) = lb_api_client::connect(CLIENT, &EVENTS, true).await {
                let service = client.hello["service"].as_str().map(str::to_string);
                if let Some(service) = service.clone() {
                    tauri::async_runtime::spawn(older_service::give_way(service));
                }
                let _ = app.emit(
                    EVENT_LINK,
                    Link {
                        connected: true,
                        service,
                    },
                );
                connected = Some(true);
                follow(&app, client).await;
            }
            if connected != Some(false) {
                let _ = app.emit(
                    EVENT_LINK,
                    Link {
                        connected: false,
                        service: None,
                    },
                );
                connected = Some(false);
            }
            sleep(RETRY).await;
        }
    });
}

/// Passes the events on in batches until the connection ends.
async fn follow(app: &AppHandle, mut client: ApiClient) {
    while let Some(first) = client.events.recv().await {
        let mut batch = vec![notice(first)];
        let deadline = Instant::now() + BATCH_WINDOW;
        let mut open = true;
        while batch.len() < BATCH_MAX {
            match timeout_at(deadline, client.events.recv()).await {
                Ok(Some(event)) => batch.push(notice(event)),
                Ok(None) => {
                    open = false;
                    break;
                }
                Err(_) => break,
            }
        }
        let _ = app.emit(EVENT_BATCH, batch);
        if !open {
            return;
        }
    }
}

fn notice((method, params): (String, Value)) -> Notice {
    Notice { method, params }
}
