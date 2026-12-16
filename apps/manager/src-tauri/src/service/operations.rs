//! Bulk actions the window follows: it names each one (`operation`), receives `bulk-progress` events
//! (`{operation, total, done, failed, finished}`) and may cancel it.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use super::bulk::{Counts, Watch};

/// Name of the progress event.
pub const EVENT_PROGRESS: &str = "bulk-progress";

/// The cancel switches of the actions under way, by the window's name for them.
#[derive(Debug, Default)]
pub struct Operations {
    running: Mutex<HashMap<String, Arc<AtomicBool>>>,
}

impl Operations {
    fn begin(&self, id: &str) -> Arc<AtomicBool> {
        let cancel = Arc::new(AtomicBool::new(false));
        if let Ok(mut running) = self.running.lock() {
            running.insert(id.to_string(), cancel.clone());
        }
        cancel
    }

    fn end(&self, id: &str) {
        if let Ok(mut running) = self.running.lock() {
            running.remove(id);
        }
    }

    /// Cancels an action; `false` when it is not (or no longer) under way.
    pub fn cancel(&self, id: &str) -> bool {
        let running = self.running.lock().ok();
        let cancel = running.as_ref().and_then(|running| running.get(id));
        cancel.is_some_and(|cancel| {
            cancel.store(true, Ordering::Relaxed);
            true
        })
    }
}

#[derive(Debug, Clone, Serialize)]
struct Progress {
    operation: String,
    total: usize,
    done: usize,
    failed: usize,
    finished: bool,
}

/// The watch of an action the window named; nothing to follow when it gave no name.
pub fn watch(app: &AppHandle, operation: Option<String>, total: usize) -> Watch {
    let Some(id) = operation else {
        return Watch::quiet();
    };
    let cancel = app.state::<Operations>().begin(&id);
    let app = app.clone();
    let report = move |counts: Counts| {
        let progress = Progress {
            operation: id.clone(),
            total,
            done: counts.done,
            failed: counts.failed,
            finished: counts.finished,
        };
        let _ = app.emit(EVENT_PROGRESS, progress);
        if counts.finished {
            app.state::<Operations>().end(&id);
        }
    };
    Watch {
        cancel,
        report: Some(Box::new(report)),
    }
}
