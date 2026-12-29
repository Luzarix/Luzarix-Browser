//! Connecting, with `lbd` started when no service answers.

use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::client::ApiClient;

/// How long a client waits for a service it started.
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// Environment variable with the `lbd` executable to start (default: `lbd` next to the running program,
/// else the installed one).
pub const LBD_VARIABLE: &str = "LB_LBD";

fn lbd_path() -> PathBuf {
    if let Some(explicit) = std::env::var_os(LBD_VARIABLE) {
        return PathBuf::from(explicit);
    }
    let name = if cfg!(windows) { "lbd.exe" } else { "lbd" };
    let beside = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join(name)))
        .unwrap_or_else(|| name.into());
    match std::env::var_os("LOCALAPPDATA") {
        Some(local) if cfg!(windows) && !beside.is_file() => {
            installed_lbd(&PathBuf::from(local)).unwrap_or(beside)
        }
        _ => beside,
    }
}

/// `lbd` in the installer's default folder below `local` (`%LOCALAPPDATA%`), when the program is installed there.
fn installed_lbd(local: &Path) -> Option<PathBuf> {
    let program = local
        .join("Programs")
        .join("Luzarix Browser")
        .join("lbd.exe");
    program.is_file().then_some(program)
}

/// Whether there is an `lbd` that [`connect`] could start.
pub fn can_start_service() -> bool {
    lbd_path().is_file()
}

/// Connects to the service as `client` (`name/version`), listening to `events`; starts `lbd` when none runs. A portable
/// copy of the program has a service of its own: the one of the `lbd` that would be started is meant.
pub async fn connect(
    client: &str,
    events: &[&str],
    start_service: bool,
) -> std::io::Result<ApiClient> {
    let lbd = lbd_path();
    let programs = lbd.parent().unwrap_or(&lbd);
    let endpoint = lb_platform::paths::api_endpoint_of(programs)?;
    let stream = match lb_platform::pipe::connect(&endpoint, Duration::from_millis(200)).await {
        Ok(stream) => stream,
        Err(_) if start_service => {
            lb_platform::detached::spawn_detached(&lbd)?;
            lb_platform::pipe::connect(&endpoint, CONNECT_TIMEOUT).await?
        }
        Err(error) => return Err(error),
    };
    ApiClient::hello(stream, client, events).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_installed_service_is_found_in_the_installers_folder() {
        let local = std::env::temp_dir().join(format!("lb-installed-{}", std::process::id()));
        assert_eq!(installed_lbd(&local), None);
        let folder = local.join("Programs").join("Luzarix Browser");
        std::fs::create_dir_all(&folder).expect("a folder");
        std::fs::write(folder.join("lbd.exe"), b"").expect("a file");
        let found = installed_lbd(&local);
        std::fs::remove_dir_all(&local).expect("removed");
        assert_eq!(found, Some(folder.join("lbd.exe")));
    }
}
