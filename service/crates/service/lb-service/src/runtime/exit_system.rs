//! Whether a profile's proxy leaves by a device of the profile's own system. Sites read the system from the TCP
//! handshake, which the proxy's device makes: a Windows page over a Linux handshake is taken for a proxy however well
//! everything else fits. Nothing in the browser can change that, only another proxy; so the user is told.

use std::sync::Arc;
use std::time::Duration;

use lb_gateway::Way;
use lb_geo::SYSTEM_SERVICES;
use lb_profile_schema::ProfileId;
use lb_profile_schema::device::os::OsName;

use super::exit_values::warn;
use super::geo::OFFLINE;
use crate::service::Service;

/// How long the services that show the handshake may take; the start does not wait for it.
const LIMIT: Duration = Duration::from_secs(20);

/// Looks beside the start of a profile behind a proxy, and warns with `network.exit_system` when the systems differ.
/// Asked once the exit is measured: the first datagrams of that may have moved the session to another device.
pub(crate) fn compare(service: &Arc<Service>, id: &ProfileId, way: &Way) {
    if std::env::var_os(OFFLINE).is_some() {
        return;
    }
    let Way::Upstream(upstream) = way else { return };
    let Ok((profile, _)) = service.profiles.get(id) else {
        return;
    };
    // Only another proxy changes it; the relays of Tor are Linux computers nearly all.
    if profile.network.route.proxy().is_none() {
        return;
    }
    let (service, id, upstream) = (service.clone(), *id, upstream.clone());
    let own = profile.device.os.name;
    tokio::spawn(async move {
        let seen = lb_geo::exit_system(upstream, &SYSTEM_SERVICES, &[], LIMIT).await;
        let Some(other) = seen.filter(|system| !system.fits(own)) else {
            return;
        };
        let own = match own {
            OsName::Windows => "Windows",
            OsName::Macos => "macOS",
        };
        let args = [
            ("exit", other.name().to_string()),
            ("profile", own.to_string()),
        ];
        warn(&service, &id, "network.exit_system", args);
    });
}
