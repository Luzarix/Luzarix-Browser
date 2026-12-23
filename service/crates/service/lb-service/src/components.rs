//! What the loops of Google's components share ([`crate::widevine`], [`crate::translation_models`]): how often they ask
//! Google's update server, and what the request says about this computer.

use std::path::PathBuf;
use std::time::Duration;

use lb_engine_store::component::Requester;

use crate::service::Service;

/// How often the service asks Google for a newer version.
pub const CHECK_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);

/// How often a loop looks whether a check is due.
pub(crate) const TICK: Duration = Duration::from_secs(60 * 60);

/// The request names the Chrome version of the newest installed engine, or of the one `LB_ENGINE_EXECUTABLE` names
/// (no engine yet: nothing to ask for).
pub(crate) fn requester(service: &Service) -> Option<Requester> {
    let named = std::env::var_os(lb_engine_store::EXECUTABLE_OVERRIDE).and_then(|executable| {
        let folder = PathBuf::from(executable).parent()?.to_path_buf();
        lb_engine_store::install::dev_version(&folder)
    });
    let chrome_version = service
        .runtime
        .engines
        .installs()
        .first()
        .map(|install| install.version.clone())
        .or(named)?
        .0;
    Some(Requester {
        chrome_version,
        os_build: lb_platform::host::os_build(),
    })
}
