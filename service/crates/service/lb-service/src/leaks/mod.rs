//! The leak check of a running profile (`profiles.check_leaks`, docs/reference/network.md "Leak tests"): a blank background tab
//! gathers WebRTC candidates and asks for a name nobody has asked for before, while the sockets of the engine's
//! processes are watched; then the facts of this computer say whether anything went past the profile's route.

mod probe;
mod verdict;
mod watch;

use std::net::{IpAddr, SocketAddr};

use lb_api::ErrorKind;
use lb_api::methods::profiles::check_leaks::LeakReport;
use lb_profile_schema::{ProfileId, Timestamp};

use crate::errors::{ApiResult, error};
use crate::runtime::geo;
use crate::service::Service;

/// The processes of a running profile's engine and the only addresses they may talk to.
struct Bounds {
    pids: Result<Vec<u32>, String>,
    allowed: Vec<SocketAddr>,
    /// The address the profile claims in its home network.
    lan: IpAddr,
}

fn bounds(service: &Service, id: &ProfileId) -> ApiResult<Bounds> {
    let hosts = service.runtime.hosts();
    let running = hosts
        .get(id)
        .and_then(|host| Some((host.group.as_ref()?, host.network.as_ref()?)));
    let Some((group, network)) = running else {
        return Err(error(ErrorKind::InvalidState, "the profile is not running"));
    };
    Ok(Bounds {
        pids: group.pids().map_err(|e| e.to_string()),
        allowed: network.addresses(),
        lan: network.lan_address(),
    })
}

/// Checks a running profile.
pub(crate) async fn check(service: &Service, id: &ProfileId) -> ApiResult<LeakReport> {
    let link = service.runtime.link(id)?;
    let bounds = bounds(service, id)?;
    let way = service.runtime.way_out(id).map(|out| out.way);
    let way = way.ok_or_else(|| error(ErrorKind::InvalidState, "the profile is not running"))?;
    let name = probe::unasked_name();
    let ((page, seen), exit) = tokio::join!(
        watch::during(probe::run(&link, id, &name), &bounds.pids),
        geo::exit_now(service, &way)
    );
    let exit = exit.map(|found| found.ips).unwrap_or_default();
    let own = lb_platform::sockets::own_addresses().map_err(|e| e.to_string());
    let asked = lb_platform::dns_cache::holds(&name).map_err(|e| e.to_string());
    let findings = vec![
        verdict::connections(&seen, &bounds.allowed),
        verdict::webrtc(&page, &own, bounds.lan, &exit),
        verdict::dns(&page, asked, &name),
    ];
    Ok(LeakReport {
        checked_at: Timestamp(
            time::OffsetDateTime::now_utc()
                .replace_nanosecond(0)
                .unwrap_or(time::OffsetDateTime::UNIX_EPOCH),
        ),
        exit_ips: exit.iter().map(ToString::to_string).collect(),
        findings,
    })
}
