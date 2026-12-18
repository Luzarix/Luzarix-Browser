//! Live view (plan §11.2 item 4): a window per running profile with the page's frames drawn natively from the frame
//! ring (`lb-screen`) and the person's mouse and keyboard going to the page as native input of the profile.

mod input;
mod mapping;
mod render;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use lb_api::common::selectors::ProfileSelector;
use lb_api::methods::frames::close::{FramesClose, FramesCloseParams};
use lb_api::methods::frames::open::{FramesKind, FramesOpen, FramesOpenParams};
use lb_screen::ScreenWindow;
use serde::Deserialize;
use tauri::{AppHandle, Manager, WebviewWindow};
use tokio::task::JoinHandle;

use crate::error::{AppError, AppResult};
use crate::service::ServiceLink;
use mapping::Geometry;
use render::Render;

pub mod commands;

/// Where the page goes in the live window: CSS pixels of its web view.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Bounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// One open live view.
#[derive(Debug)]
struct LiveView {
    profile: String,
    frames: lb_api::methods::frames::open::FramesId,
    screen: ScreenWindow,
    render: Render,
    input: JoinHandle<()>,
    geometry: Arc<Mutex<Geometry>>,
}

/// The open live views by window label.
#[derive(Debug, Default)]
pub struct LiveViews(Mutex<HashMap<String, LiveView>>);

fn failure(message: impl Into<String>) -> AppError {
    AppError {
        kind: "internal_error".into(),
        message: message.into(),
        detail: None,
    }
}

/// Physical pixels of `bounds` in `window`.
fn physical(window: &WebviewWindow, bounds: Bounds) -> (i32, i32, u32, u32) {
    let scale = window.scale_factor().unwrap_or(1.0);
    let at = |value: f64| (value * scale).round();
    (
        at(bounds.x) as i32,
        at(bounds.y) as i32,
        at(bounds.width).max(0.0) as u32,
        at(bounds.height).max(0.0) as u32,
    )
}

/// Creates the screen window inside `window` on the UI thread; its events go to the returned receiver.
async fn create_screen(
    app: &AppHandle,
    window: &WebviewWindow,
) -> AppResult<(
    ScreenWindow,
    tokio::sync::mpsc::UnboundedReceiver<lb_screen::ScreenInput>,
)> {
    let parent = window.hwnd().map_err(|error| failure(error.to_string()))?.0 as isize;
    let (events, receiver) = tokio::sync::mpsc::unbounded_channel();
    let (done, created) = tokio::sync::oneshot::channel();
    app.run_on_main_thread(move || {
        let sink: lb_screen::Sink = Box::new(move |event| {
            let _ = events.send(event);
        });
        let _ = done.send(ScreenWindow::create(parent, sink));
    })
    .map_err(|error| failure(error.to_string()))?;
    let screen = created
        .await
        .map_err(|error| failure(error.to_string()))?
        .map_err(failure)?;
    Ok((screen, receiver))
}

/// The frame delivery of a live view: the active page as a ring, at most 60 frames a second, full size.
fn frames_params(id: &str) -> FramesOpenParams {
    FramesOpenParams {
        profile: ProfileSelector(id.to_string()),
        page: None,
        kind: FramesKind::Ring,
        max_fps: Some(60),
        max_size: None,
    }
}

/// Starts the live view of profile `id` in the window `label`: frames of its active page, input back to it.
/// Returns the frame size (device pixels), for the window to keep the page's proportions.
async fn attach(
    app: &AppHandle,
    link: &ServiceLink,
    label: &str,
    id: &str,
    bounds: Bounds,
) -> AppResult<(u32, u32)> {
    let window = app
        .get_webview_window(label)
        .ok_or_else(|| failure("no such window"))?;
    detach(app, link, label).await;
    let handle = link.call::<FramesOpen>(&frames_params(id)).await?;
    let size = (handle.width, handle.height);
    let (screen, events) = create_screen(app, &window).await?;
    let (x, y, width, height) = physical(&window, bounds);
    let geometry = Arc::new(Mutex::new(Geometry {
        view: (width, height),
        ..Geometry::default()
    }));
    let render = Render::start(screen.hwnd(), handle.name, geometry.clone())
        .map_err(|error| failure(error.to_string()))?;
    let input = tokio::spawn(input::forward(
        link.clone(),
        id.to_string(),
        geometry.clone(),
        events,
    ));
    place(app, screen.hwnd(), (x, y, width, height));
    let view = LiveView {
        profile: id.to_string(),
        frames: handle.frames,
        screen,
        render,
        input,
        geometry,
    };
    app.state::<LiveViews>()
        .0
        .lock()
        .map_err(|_| failure("live views"))?
        .insert(label.to_string(), view);
    Ok(size)
}

/// Places the screen window `hwnd` on the UI thread.
fn place(app: &AppHandle, hwnd: isize, (x, y, width, height): (i32, i32, u32, u32)) {
    let _ = app.run_on_main_thread(move || lb_screen::place_window(hwnd, x, y, width, height));
}

/// Stops the live view of window `label`, if any: drawing, input, the frame delivery, the screen window.
async fn detach(app: &AppHandle, link: &ServiceLink, label: &str) {
    let view = app
        .state::<LiveViews>()
        .0
        .lock()
        .ok()
        .and_then(|mut views| views.remove(label));
    let Some(view) = view else { return };
    view.input.abort();
    view.render.stop();
    let params = FramesCloseParams {
        profile: ProfileSelector(view.profile.clone()),
        frames: view.frames,
    };
    let _ = link.call::<FramesClose>(&params).await;
    let screen = view.screen;
    let _ = app.run_on_main_thread(move || screen.destroy());
    drop(view.geometry);
}
