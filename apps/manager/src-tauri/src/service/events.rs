//! The service's events to the window, for the life of the application: a second connection that lists the events
//! the window needs, connecting again (and starting `lbd`) whenever it ends.
//!
//! - `lbd-link` — `{connected, service}` when the connection comes or goes; the window reloads its lists on `true`.
//! - `lbd-events` — `[{method, params}]`: the `lba/1` events as they are, gathered for a moment so that a thousand
//!   profiles created at once reach the window as a few batches, not a thousand renders.
//! - `page.*` and `dialog.opened` go straight to the live view of their profile.

use std::time::Duration;

use lb_api_client::ApiClient;
use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, Emitter};
use tokio::time::{Instant, sleep, timeout_at};

use super::CLIENT;
use crate::live;
use crate::program::older_service;

/// Name of the link event.
pub const EVENT_LINK: &str = "lbd-link";
/// Name of the event batch.
pub const EVENT_BATCH: &str = "lbd-events";

const EVENTS: [&str; 8] = [
    "profile.*",
    "folders.*",
    "proxy.*",
    "engine.*",
    "extensions.*",
    "tor.*",
    "page.*",
    DIALOG,
];
/// The events of pages, for the live views alone.
const PAGES: &str = "page.";
const DIALOG: &str = "dialog.opened";
const CURSOR: &str = "page.cursor";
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
        let mut batch: Vec<Notice> = for_window(app, first).into_iter().collect();
        let deadline = Instant::now() + BATCH_WINDOW;
        let mut open = true;
        while !batch.is_empty() && batch.len() < BATCH_MAX {
            match timeout_at(deadline, client.events.recv()).await {
                Ok(Some(event)) => batch.extend(for_window(app, event)),
                Ok(None) => {
                    open = false;
                    break;
                }
                Err(_) => break,
            }
        }
        if !batch.is_empty() {
            let _ = app.emit(EVENT_BATCH, batch);
        }
        if !open {
            return;
        }
    }
}

/// The event as the main window gets it; those of pages go to the live views instead, without waiting for a batch.
fn for_window(app: &AppHandle, (method, params): (String, Value)) -> Option<Notice> {
    if method == DIALOG {
        live::dialogs::opened(app, &params);
    } else if method == CURSOR {
        if let Ok(change) = serde_json::from_value(params) {
            live::show_cursor(app, change);
        }
    } else if method.starts_with(PAGES) {
        live::pages::changed(app, &params);
    } else {
        return Some(Notice { method, params });
    }
    None
}
