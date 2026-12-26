//! The launch of an engine host: its arguments and environment (ADR 0004, ADR 0008).

use std::io;
use std::path::Path;
use std::time::Duration;

use lb_control::ENV_ANISOTROPIC_FILTERING;
use lb_control::contexts::ContextOpenParams;
use lb_engine_store::EngineInstall;
use lb_launcher::LaunchSpec;
use lb_profile_schema::start::WindowMode;
use serde_json::{Value, json};

/// Environment variables passed from the service to its hosts (the fake engine's switches, for tests).
const PASSED_PREFIX: &str = "LB_FAKE_ENGINE_";

/// Engine arguments every host gets. From an elevated service Chromium would relaunch itself de-elevated through the
/// shell and lose the environment that carries the `lbc/1` channel (spike A-04, ADR 0004).
const ENGINE_ARGS: &[&str] = &["--do-not-de-elevate", "--no-first-run"];

/// The launch of the host that will open `context`: its own user data folder keeps hosts apart (Chromium hands a start over to a running browser
/// of the same folder) and keeps the start profile Chrome loads before any context out of the profile. The window mode
/// and the network route are the host's: Chromium picks its screen, window classes and network at start (ADR 0008). So is
/// the anisotropic filtering, which a graphics driver forces on a whole program (ADR 0012).
pub(crate) fn spec(
    install: &EngineInstall,
    host_data: &Path,
    context: &ContextOpenParams,
    route: Vec<(String, String)>,
) -> LaunchSpec {
    let mut env: Vec<(String, String)> = std::env::vars()
        .filter(|(name, _)| name.starts_with(PASSED_PREFIX))
        .collect();
    env.extend(route);
    let anisotropy = context.model.host_anisotropy();
    if let Some(level) = anisotropy {
        env.push((ENV_ANISOTROPIC_FILTERING.to_string(), level.to_string()));
    }
    let mut args: Vec<String> = ENGINE_ARGS.iter().map(|arg| (*arg).to_string()).collect();
    args.push(format!("--user-data-dir={}", host_data.display()));
    args.push(match context.settings.window_mode {
        WindowMode::Offscreen => "--luzarix-window=offscreen".to_string(),
        WindowMode::Visible => "--luzarix-window=visible".to_string(),
    });
    LaunchSpec {
        executable: install.executable.clone(),
        args,
        env,
        start_timeout: Duration::from_secs(60),
    }
}

/// The host's own folder before its start: Chrome's interface locale (`intl.app_locale` of `Local State`) is the one
/// Chrome has on a computer set up in the model's first language (`de-DE` → `de`). A page sees it in the default
/// locale of `Intl`, in the browser's own words (the file chooser button, form controls) and in the default fonts and
/// encoding. Whatever else Chrome keeps there stays.
pub(crate) fn prepare_host_folder(host_data: &Path, language: &str) -> io::Result<()> {
    std::fs::create_dir_all(host_data)?;
    let path = host_data.join("Local State");
    let mut state: Value = std::fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .filter(Value::is_object)
        .unwrap_or_else(|| json!({}));
    if !state["intl"].is_object() {
        state["intl"] = json!({});
    }
    state["intl"]["app_locale"] = json!(lb_locale::interface_locale(language));
    std::fs::write(path, serde_json::to_vec(&state)?)
}
