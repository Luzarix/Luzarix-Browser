//! When `lbd` ends: on `service.shutdown`, or after the quiet period (`idle_exit_minutes`, 0 = never) without
//! connected clients and running profiles. A service that listens to the network stays: a client of the network could
//! not start it again.

use std::time::{Duration, Instant};

use lb_server::Server;
use lb_service::Service;

/// Environment variable with the quiet period in seconds (overrides the setting; tests).
pub(crate) const QUIET_SECONDS_VARIABLE: &str = "LB_QUIET_SECONDS";

fn quiet_period(service: &Service) -> Option<Duration> {
    if let Some(seconds) = std::env::var(QUIET_SECONDS_VARIABLE)
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
    {
        return Some(Duration::from_secs(seconds));
    }
    let minutes = service.settings().idle_exit_minutes;
    (minutes > 0).then(|| Duration::from_secs(u64::from(minutes) * 60))
}

/// Returns when the service should end.
pub(crate) async fn until_done(service: &Service, server: &Server) {
    let mut shutdown = service.shutdown_requested();
    let mut quiet_since = Instant::now();
    loop {
        tokio::select! {
            _ = shutdown.changed() => return,
            _ = tokio::time::sleep(Duration::from_millis(500)) => {}
        }
        let expected = service.remote_access.listening();
        if expected || server.connections() > 0 || service.running_count() > 0 {
            quiet_since = Instant::now();
        } else if quiet_period(service).is_some_and(|period| quiet_since.elapsed() >= period) {
            return;
        }
    }
}
