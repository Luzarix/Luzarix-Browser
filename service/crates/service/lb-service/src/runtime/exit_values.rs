//! The values a profile takes from its route's exit (plan §4.6 row 11), looked at before every run and pinned in
//! `state.json`: the exit addresses, whether the route carries UDP, the languages, keyboard, time zone and a position
//! near the exit; the device's font and voice sets are those of the same language.
//!
//! They are resolved at the first start, when the profile got another proxy, and when its proxy's exit moved to another
//! country or time zone: a computer whose clock or languages belong to another place than its address stands out on
//! every site. While the route stays where it was, the values stay too; only what the network itself shows (the
//! addresses, UDP) follows. A route that does not answer changes nothing. A profile without values yet does not run
//! behind a proxy that stays silent (`profile.warning` `network.no_exit`): sites would see a clock and languages that
//! belong to another place than its address. Without a proxy, and when only the place of the address is not known, it
//! runs with fallbacks (`network.geo_unresolved`).

use std::collections::BTreeMap;
use std::time::Duration;

use lb_api::events::profile::{ProfileWarning, WarningSource};
use lb_gateway::Way;
use lb_geo::{Located, Look, look};
use lb_profile_schema::locale::CountryCode;
use lb_profile_schema::resolved::{Exit, Resolved, WebRtcEffective};
use lb_profile_schema::validation::MessageKey;
use lb_profile_schema::{AutoOr, Profile, ProfileId, ProfileState, Timestamp};
use lb_udp_relay::UdpSupport;

use super::exit_measure::{UDP, Unknown, carries_udp, measure};
use super::geo::{OFFLINE, ip_services};
use super::language_sets;
use crate::service::Service;

/// How long a start waits for a route whose exit is known.
const LOOK: Duration = Duration::from_secs(4);

/// A route that was silent to datagrams the last time gets less time for them than [`UDP`].
const UDP_AGAIN: Duration = Duration::from_millis(2500);

/// Brings the profile's values in line with the exit of `way` and reports a failure; an error means that the profile
/// must not run.
pub(crate) async fn pin(service: &Service, id: &ProfileId, way: &Way) -> Result<(), String> {
    if std::env::var_os(OFFLINE).is_some() {
        return Ok(());
    }
    let Err(unknown) = follow(service, id, way).await else {
        return Ok(());
    };
    tracing::warn!(profile = %id.0, "geo values not resolved: {unknown}");
    match unknown {
        Unknown::Stopped => Err(unknown.to_string()),
        Unknown::Silent(reason) if follows_the_exit(service, id) => {
            warn(service, id, "network.no_exit", [("reason", reason.clone())]);
            Err(reason)
        }
        Unknown::Silent(reason) | Unknown::Place(reason) => {
            warn(service, id, "network.geo_unresolved", [("reason", reason)]);
            Ok(())
        }
    }
}

/// Whether the clock or the languages of a profile behind a proxy are those of the proxy's exit; the user may have set
/// both.
fn follows_the_exit(service: &Service, id: &ProfileId) -> bool {
    let auto = |profile: &Profile| {
        let locale = &profile.locale;
        locale.languages == AutoOr::default() || locale.timezone == AutoOr::default()
    };
    let found = service.profiles.get(id);
    found.is_ok_and(|(profile, _)| profile.network.proxy.is_some() && auto(&profile))
}

async fn follow(service: &Service, id: &ProfileId, way: &Way) -> Result<(), Unknown> {
    let (profile, mut state) = service.profiles.get(id).map_err(|e| e.to_string())?;
    let Way::Upstream(upstream) = way else {
        return Err(Unknown::Place("the route is blocked".into()));
    };
    let same_route = state.resolved.proxy == profile.network.proxy;
    let known = state.resolved.exit.clone().filter(|_| same_route);
    let Some(known) = known else {
        let located = measure(service, &profile, way, upstream).await?;
        return Ok(resolve(service, &profile, &mut state, located)?);
    };
    let services = ip_services(&service.settings());
    let wait = if known.udp { UDP } else { UDP_AGAIN };
    let (found, udp) = tokio::join!(
        look(upstream.clone(), &services, &known.ips, LOOK),
        carries_udp(&profile, upstream, &known.ips, wait)
    );
    match found.map_err(|e| e.to_string())? {
        Look::Silent => {
            tracing::warn!(profile = %id.0, "the route's exit did not answer; its values stay");
            Ok(())
        }
        Look::Same if !matches!(udp, UdpSupport::Elsewhere(_)) => {
            let before = state.resolved.clone();
            let silent = udp == UdpSupport::Silent;
            let udp = udp == UdpSupport::Works || (silent && known.udp);
            set_udp(&mut state.resolved, udp);
            Ok(write_changed(service, &mut state, &before)?)
        }
        // Another exit now, or the UDP association has just moved the session to one (`lb_proxy_check::route`).
        Look::Same | Look::Other => {
            let located = measure(service, &profile, way, upstream).await?;
            let zone = state.resolved.timezone.as_ref();
            if located.exit.country == known.country && Some(&located.timezone) == zone {
                let before = state.resolved.clone();
                let udp = located.exit.udp;
                state.resolved.exit = Some(located.exit);
                set_udp(&mut state.resolved, udp);
                return Ok(write_changed(service, &mut state, &before)?);
            }
            exit_moved(service, id, &known.country, &located.exit.country);
            Ok(resolve(service, &profile, &mut state, located)?)
        }
    }
}

fn set_udp(resolved: &mut Resolved, udp: bool) {
    if let Some(exit) = &mut resolved.exit {
        exit.udp = udp;
    }
    resolved.webrtc = Some(WebRtcEffective::ProxyUdp);
    resolved.quic = Some(udp);
}

fn write_changed(
    service: &Service,
    state: &mut ProfileState,
    before: &Resolved,
) -> Result<(), String> {
    if state.resolved == *before {
        return Ok(());
    }
    let written = service.profiles.write_state(state);
    written.map(|_| ()).map_err(|e| e.to_string())
}

/// Pins every value of the exit.
fn resolve(
    service: &Service,
    profile: &Profile,
    state: &mut ProfileState,
    located: Located,
) -> Result<(), String> {
    language_sets::follow(service, profile, &located.exit.country)?;
    let udp = located.exit.udp;
    state.resolved = Resolved {
        at: Some(Timestamp(
            time::OffsetDateTime::now_utc()
                .replace_nanosecond(0)
                .unwrap_or(time::OffsetDateTime::UNIX_EPOCH),
        )),
        proxy: profile.network.proxy,
        exit: Some(located.exit),
        languages: Some(located.languages),
        timezone: Some(located.timezone),
        geolocation: located.geolocation,
        keyboard: Some(located.keyboard),
        ..Resolved::default()
    };
    set_udp(&mut state.resolved, udp);
    let written = service.profiles.write_state(state);
    written.map(|_| ()).map_err(|e| e.to_string())
}

/// Keeps the address a running profile leaves from now. An exit in another country is left to the next start: the values
/// of the run belong to the one before.
pub(super) fn keep_exit(service: &Service, id: &ProfileId, found: &Exit) {
    let Ok((_, mut state)) = service.profiles.get(id) else {
        return;
    };
    let before = state.resolved.clone();
    if let Some(exit) = &mut state.resolved.exit
        && exit.country == found.country
    {
        exit.ips.clone_from(&found.ips);
    }
    if let Err(problem) = write_changed(service, &mut state, &before) {
        tracing::warn!(profile = %id.0, "the exit's address was not kept: {problem}");
    }
}

/// Tells the clients that the proxy of a profile leaves in another country (or time zone) than before.
pub(crate) fn exit_moved(service: &Service, id: &ProfileId, from: &CountryCode, to: &CountryCode) {
    let args = [("from", from.0.clone()), ("to", to.0.clone())];
    warn(service, id, "network.exit_moved", args);
}

pub(super) fn warn<const N: usize>(
    service: &Service,
    id: &ProfileId,
    key: &str,
    args: [(&str, String); N],
) {
    service.events.publish(&ProfileWarning {
        id: *id,
        source: WarningSource::Network,
        message_key: MessageKey(key.into()),
        args: BTreeMap::from(args.map(|(name, value)| (name.to_string(), value))),
    });
}
