//! The input task of a live view: the screen window's events, in order, become `lba/1` input calls of the profile's
//! active page; queued pointer moves collapse into the newest one, so a slow call never builds a backlog.

use std::sync::{Arc, Mutex};

use lb_api::common::selectors::ProfileSelector;
use lb_api::methods::input::key::{InputKey, KeyParams};
use lb_api::methods::input::mouse::{InputMouse, MouseParams};
use lb_api::methods::input::wheel::{InputWheel, WheelParams};
use lb_screen::ScreenInput;
use tokio::sync::mpsc::UnboundedReceiver;

use super::mapping::{Geometry, PageInput, page_input};
use crate::service::ServiceLink;

/// Sends the events of `events` to the profile `id` until the screen window is gone.
pub(super) async fn forward(
    link: ServiceLink,
    id: String,
    geometry: Arc<Mutex<Geometry>>,
    mut events: UnboundedReceiver<ScreenInput>,
) {
    while let Some(mut event) = events.recv().await {
        while matches!(event, ScreenInput::Move(..)) {
            match events.try_recv() {
                Ok(next) => event = next,
                Err(_) => break,
            }
        }
        let current = geometry.lock().map(|value| *value).unwrap_or_default();
        if let Some(call) = page_input(&event, &current) {
            send(&link, &id, call).await;
        }
    }
}

/// One call; an error (the page is gone, the profile stopped) drops the event.
async fn send(link: &ServiceLink, id: &str, call: PageInput) {
    let profile = ProfileSelector(id.to_string());
    let _ = match call {
        PageInput::Mouse(event) => link
            .call::<InputMouse>(&MouseParams {
                profile,
                page: None,
                event,
                raw: true,
            })
            .await
            .map(drop),
        PageInput::Wheel(event) => link
            .call::<InputWheel>(&WheelParams {
                profile,
                page: None,
                event,
            })
            .await
            .map(drop),
        PageInput::Key(event) => link
            .call::<InputKey>(&KeyParams {
                profile,
                page: None,
                event,
            })
            .await
            .map(drop),
    };
}
