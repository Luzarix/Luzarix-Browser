//! The manager window (`main`, from `tauri.conf.json`) and its development options.

use tauri::{AppHandle, WebviewWindowBuilder};

use crate::program::copy;

/// Debug builds only: the DevTools port of the window's web view (tests drive the interface through it); `0` turns it
/// off. 9344, because 9333 is often taken by remote desktop tools.
pub const DEBUG_PORT_VARIABLE: &str = "LUZARIX_BROWSER_MANAGER_DEBUG_PORT";
const DEFAULT_DEBUG_PORT: u16 = 9344;
/// WebView2 options Tauri uses by default; the debug port is added to them.
const DEFAULT_BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection";

/// Debug builds only: `1` opens the window with DevTools beside it and keeps the web view's own context menu
/// ("Inspect"), for looking at the interface element by element.
pub const INSPECT_VARIABLE: &str = "LUZARIX_BROWSER_MANAGER_INSPECT";
/// Tells the interface to leave the context menu alone (`src/main.tsx`).
const INSPECT_SCRIPT: &str = "window.luzarixInspect = true;";

fn inspect() -> bool {
    cfg!(debug_assertions) && std::env::var(INSPECT_VARIABLE).is_ok_and(|value| value == "1")
}

fn debug_port() -> Option<u16> {
    if !cfg!(debug_assertions) {
        return None;
    }
    let port = match std::env::var(DEBUG_PORT_VARIABLE) {
        Ok(text) => text.trim().parse().ok()?,
        Err(_) => DEFAULT_DEBUG_PORT,
    };
    (port != 0).then_some(port)
}

/// Opens the manager window.
pub fn open_main(app: &AppHandle) -> tauri::Result<()> {
    let config = app
        .config()
        .app
        .windows
        .iter()
        .find(|window| window.label == "main")
        .cloned()
        .unwrap_or_default();
    let mut builder = with_web_options(WebviewWindowBuilder::from_config(app, &config)?);
    if inspect() {
        builder = builder.initialization_script(INSPECT_SCRIPT);
    }
    let window = builder.build()?;
    #[cfg(debug_assertions)]
    if inspect() {
        window.open_devtools();
    }
    #[cfg(not(debug_assertions))]
    drop(window);
    Ok(())
}

/// The web view options every window of the manager shares: WebView2 refuses a second web view whose options
/// differ from the first one's (0x8007139F), so the live windows take them too.
pub fn with_web_options<'a, R: tauri::Runtime, M: tauri::Manager<R>>(
    builder: WebviewWindowBuilder<'a, R, M>,
) -> WebviewWindowBuilder<'a, R, M> {
    let builder = match copy::web_folder() {
        Some(folder) => builder.data_directory(folder),
        None => builder,
    };
    match debug_port() {
        Some(port) => builder.additional_browser_args(&format!(
            "{DEFAULT_BROWSER_ARGS} --remote-debugging-port={port}"
        )),
        None => builder,
    }
}
