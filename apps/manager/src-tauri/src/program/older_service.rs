//! After an update the service of the version before still runs, for the profiles it started. Once none of them runs, it
//! is asked to end, and the next connection starts the installed one.

use std::time::Duration;

use lb_api::methods::service::shutdown::{ServiceShutdown, ShutdownParams};
use lb_api_client::CallError;
use semver::Version;
use tokio::time::sleep;

use crate::service::CLIENT;

/// How long profiles are given before the service is asked again.
const AGAIN: Duration = Duration::from_secs(60);

/// Whether `service` (`lbd/0.1.0`) is older than the manager. Another program's service, or a newer one, is left alone.
fn is_older(service: &str, manager: &str) -> bool {
    let version = service
        .strip_prefix("lbd/")
        .and_then(|text| Version::parse(text).ok());
    match (version, Version::parse(manager)) {
        (Some(service), Ok(manager)) => service < manager,
        _ => false,
    }
}

/// Ends the running `service` (as it names itself) when it is older than the manager, as soon as no profile runs.
pub async fn give_way(service: String) {
    if !is_older(&service, env!("CARGO_PKG_VERSION")) {
        return;
    }
    // A connection of its own, which starts nothing: when it ends, that service has ended.
    let Ok(client) = lb_api_client::connect(CLIENT, &[], false).await else {
        return;
    };
    let quietly = ShutdownParams {
        stop_profiles: false,
    };
    while let Err(CallError::Api(_)) = client.call::<ServiceShutdown>(&quietly).await {
        sleep(AGAIN).await;
    }
}

#[cfg(test)]
mod tests {
    use super::is_older;

    #[test]
    fn only_an_older_service_of_ours_gives_way() {
        assert!(is_older("lbd/0.1.0", "0.2.0"));
        assert!(is_older("lbd/0.9.0", "0.10.0"));
        assert!(!is_older("lbd/0.2.0", "0.2.0"));
        assert!(!is_older("lbd/0.3.0", "0.2.0"));
        assert!(!is_older("workflow-builder/0.1.0", "0.2.0"));
        assert!(!is_older("", "0.2.0"));
    }
}
