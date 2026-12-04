//! Connecting, with `lbd` started when no service answers.

use std::path::PathBuf;
use std::time::Duration;

use crate::client::ApiClient;

/// How long a client waits for a service it started.
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// Environment variable with the `lbd` executable to start (default: `lbd` next to the running program).
pub const LBD_VARIABLE: &str = "LB_LBD";

fn lbd_path() -> PathBuf {
    if let Some(explicit) = std::env::var_os(LBD_VARIABLE) {
        return PathBuf::from(explicit);
    }
    let name = if cfg!(windows) { "lbd.exe" } else { "lbd" };
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join(name)))
        .unwrap_or_else(|| name.into())
}

/// Connects to the service as `client` (`name/version`), listening to `events`; starts `lbd` when none runs.
pub async fn connect(
    client: &str,
    events: &[&str],
    start_service: bool,
) -> std::io::Result<ApiClient> {
    let endpoint = lb_platform::paths::api_endpoint()?;
    let stream = match lb_platform::pipe::connect(&endpoint, Duration::from_millis(200)).await {
        Ok(stream) => stream,
        Err(_) if start_service => {
            lb_platform::detached::spawn_detached(&lbd_path())?;
            lb_platform::pipe::connect(&endpoint, CONNECT_TIMEOUT).await?
        }
        Err(error) => return Err(error),
    };
    ApiClient::hello(stream, client, events).await
}
