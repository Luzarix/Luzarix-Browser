//! The input loop of a view: the window's events, in order, to the page.

use std::sync::{Arc, Mutex};

use lb_api::common::selectors::{PageId, ProfileSelector};
use lb_screen::ScreenInput;
use tokio::sync::mpsc::UnboundedReceiver;

use super::{Geometry, page_input};
use crate::Browser;

/// Sends the events of `events` (from the sink of a screen window) to `page` of `profile` until the sender is gone.
/// Queued pointer moves collapse into the newest one, so a slow call never builds a backlog; a failed call (the page
/// closed, the profile stopped) drops its event.
pub async fn forward(
    browser: Browser,
    profile: ProfileSelector,
    page: Option<PageId>,
    geometry: Arc<Mutex<Geometry>>,
    mut events: UnboundedReceiver<ScreenInput>,
) {
    let mut waiting = None;
    loop {
        let event = match waiting.take() {
            Some(event) => event,
            None => match events.recv().await {
                Some(event) => event,
                None => return,
            },
        };
        let event = newest_move(event, &mut events, &mut waiting);
        let current = geometry.lock().map(|value| *value).unwrap_or_default();
        if let Some(call) = page_input(&event, &current) {
            let _ = call.send(&browser, &profile, page.as_ref()).await;
        }
    }
}

/// The last of the pointer moves queued from `event` on; the event that ended the run stays `waiting`.
fn newest_move(
    mut event: ScreenInput,
    events: &mut UnboundedReceiver<ScreenInput>,
    waiting: &mut Option<ScreenInput>,
) -> ScreenInput {
    while matches!(event, ScreenInput::Move(..)) {
        match events.try_recv() {
            Ok(next @ ScreenInput::Move(..)) => event = next,
            Ok(other) => {
                *waiting = Some(other);
                break;
            }
            Err(_) => break,
        }
    }
    event
}
