//! Commands of the live view: open its window, attach the page's frames to the place the window leaves for them, follow
//! that place on resize, close; and the page controls of its toolbar (address, back, forward, reload).

use lb_api::common::selectors::{PageId, ProfileSelector};
use lb_api::common::wait::WaitUntil;
use lb_api::methods::pages::back::PagesBack;
use lb_api::methods::pages::forward::PagesForward;
use lb_api::methods::pages::navigate::{NavigateParams, PagesNavigate};
use lb_api::methods::pages::navigation::HistoryParams;
use lb_api::methods::pages::reload::{PagesReload, ReloadParams};
use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindowBuilder, WindowEvent};

use super::{Bounds, LiveViews, attach, detach, failure, physical, place};
use crate::error::AppResult;
use crate::service::ServiceLink;

/// The live window of profile `id` (opened or brought to the front).
#[tauri::command(rename_all = "snake_case")]
pub async fn live_open(
    app: AppHandle,
    link: State<'_, ServiceLink>,
    id: String,
    name: String,
) -> AppResult<()> {
    let label = format!("live-{id}");
    if let Some(window) = app.get_webview_window(&label) {
        let _ = window.set_focus();
        return Ok(());
    }
    let url = WebviewUrl::App(format!("index.html#/live/{id}").into());
    let window = crate::window::with_web_options(WebviewWindowBuilder::new(&app, &label, url))
        .title(format!("{name} — Luzarix Browser"))
        .inner_size(1280.0, 860.0)
        .min_inner_size(640.0, 420.0)
        .prevent_overflow()
        .build()
        .map_err(|error| failure(error.to_string()))?;
    let (handle, link) = (app.clone(), link.inner().clone());
    window.on_window_event(move |event| {
        if matches!(event, WindowEvent::Destroyed) {
            let (app, link, label) = (handle.clone(), link.clone(), format!("live-{id}"));
            tauri::async_runtime::spawn(async move { detach(&app, &link, &label).await });
        }
    });
    Ok(())
}

/// Starts drawing `page` of profile `id` (its active page without one) in the live window `label`, at `bounds` of its web view; the frame size back.
#[tauri::command(rename_all = "snake_case")]
pub async fn live_attach(
    app: AppHandle,
    link: State<'_, ServiceLink>,
    label: String,
    id: String,
    page: Option<PageId>,
    bounds: Bounds,
) -> AppResult<(u32, u32)> {
    attach(&app, &link, &label, (&id, page), bounds).await
}

/// Moves the page's place in the live window `label` (after a resize).
#[tauri::command(rename_all = "snake_case")]
pub async fn live_bounds(app: AppHandle, label: String, bounds: Bounds) -> AppResult<()> {
    let window = app
        .get_webview_window(&label)
        .ok_or_else(|| failure("no such window"))?;
    let placed = physical(&window, bounds);
    let hwnd = {
        let views = app.state::<LiveViews>();
        let mut views = views.0.lock().map_err(|_| failure("live views"))?;
        let Some(view) = views.get_mut(&label) else {
            return Ok(());
        };
        if let Ok(mut geometry) = view.geometry.lock() {
            geometry.view = (placed.2, placed.3);
        }
        view.screen.hwnd()
    };
    place(&app, hwnd, placed);
    Ok(())
}

/// Navigates the profile's active page to `url`.
#[tauri::command(rename_all = "snake_case")]
pub async fn live_navigate(link: State<'_, ServiceLink>, id: String, url: String) -> AppResult<()> {
    let params = NavigateParams {
        profile: ProfileSelector(id),
        page: None,
        url,
        referrer: None,
        wait: WaitUntil::Commit,
        timeout_ms: None,
    };
    link.call::<PagesNavigate>(&params).await.map(drop)
}

/// `back`, `forward` or `reload` of the profile's active page.
#[tauri::command(rename_all = "snake_case")]
pub async fn live_history(link: State<'_, ServiceLink>, id: String, step: String) -> AppResult<()> {
    let profile = ProfileSelector(id);
    let history = HistoryParams {
        profile: profile.clone(),
        page: None,
        wait: WaitUntil::Commit,
        timeout_ms: None,
    };
    match step.as_str() {
        "back" => link.call::<PagesBack>(&history).await.map(drop),
        "forward" => link.call::<PagesForward>(&history).await.map(drop),
        _ => {
            let params: ReloadParams =
                serde_json::from_value(serde_json::json!({ "profile": profile }))
                    .map_err(|error| failure(error.to_string()))?;
            link.call::<PagesReload>(&params).await.map(drop)
        }
    }
}
