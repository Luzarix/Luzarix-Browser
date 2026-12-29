//! API views of stored data.

use lb_api::methods::profiles::info::{ProfileInfo, ProfileSummary, RunStatus, StartWait, TorUse};
use lb_api::methods::proxies::info::ProxyInfo;
use lb_profile_schema::network::ProxyId;
use lb_profile_schema::profile::{FolderName, ProfileName, Tag};
use lb_profile_schema::{Profile, ProfileId, ProfileState};
use lb_store::profiles::index::ProfileRow;
use lb_store::proxies::ProxyRecord;

use crate::proxy_url::protocol;
use crate::service::Service;

/// `profiles.get` view of a profile.
pub fn profile_info(service: &Service, profile: Profile, state: ProfileState) -> ProfileInfo {
    let id = profile.id;
    let status = service.registry.status(&profile.id);
    let waiting_for = waiting_for(service, &profile.id, status);
    let error = service.registry.problem(&profile.id);
    let creator = service.registry.creator(&profile.id);
    let (engine, started_by) = service.runtime.describe(&profile.id);
    let cdp_url = service.cdp.url(&profile.id);
    ProfileInfo {
        profile,
        state,
        status,
        waiting_for,
        creator,
        engine,
        started_by,
        error,
        cdp_url,
        continuity: crate::transfer::continuity::report(service, &id),
    }
}

/// What a profile that is starting waits for.
fn waiting_for(service: &Service, id: &ProfileId, status: RunStatus) -> Option<StartWait> {
    (status == RunStatus::Starting)
        .then(|| service.runtime.waiting_for(id))
        .flatten()
}

/// The way through Tor, with the country of the exit it had last.
fn tor_use(service: &Service, row: &ProfileRow) -> Option<TorUse> {
    let tor = row.route.tor()?;
    let state = service.profiles.get(&row.id).ok();
    let exit = state.and_then(|(_, state)| state.resolved.exit_through(&row.route).cloned());
    Some(TorUse {
        country: tor.country.clone(),
        exit: exit.map(|exit| exit.country),
    })
}

/// A list row from the index.
pub fn summary(service: &Service, row: &ProfileRow) -> ProfileSummary {
    let status = service.registry.status(&row.id);
    ProfileSummary {
        id: row.id,
        name: ProfileName(row.name.clone()),
        folder: row.folder.clone().map(FolderName),
        tags: row.tags.iter().cloned().map(Tag).collect(),
        labels: row.labels.clone(),
        color: row.color,
        os: row.os,
        proxy: row.route.proxy().copied(),
        tor: tor_use(service, row),
        status,
        waiting_for: waiting_for(service, &row.id, status),
        revision: row.revision,
        transferred: false,
        last_started_at: None,
    }
}

/// A list row of a full profile.
pub fn summary_of(service: &Service, profile: &Profile) -> ProfileSummary {
    summary(service, &ProfileRow::of(profile))
}

/// The view of a stored proxy.
pub fn proxy_info(service: &Service, record: &ProxyRecord) -> ProxyInfo {
    let password = service.secrets.proxy_password(&record.id.to_string());
    proxy_view(service, record, password.is_ok_and(|known| known.is_some()))
}

/// The views of many stored proxies: the secrets are opened once for all of them, not once for each.
pub fn proxy_infos(service: &Service, records: &[&ProxyRecord]) -> Vec<ProxyInfo> {
    let secured = service.secrets.proxies_with_password().unwrap_or_default();
    records
        .iter()
        .map(|record| proxy_view(service, record, secured.contains(&record.id.to_string())))
        .collect()
}

fn proxy_view(service: &Service, record: &ProxyRecord, has_password: bool) -> ProxyInfo {
    let id = ProxyId(record.id);
    ProxyInfo {
        id,
        name: record.name.clone(),
        protocol: protocol(&record.protocol)
            .unwrap_or(lb_api::methods::proxies::info::ProxyProtocol::Http),
        host: record.host.clone(),
        port: record.port,
        username: record.username.clone(),
        has_password,
        tags: record.tags.clone(),
        rotate_url: record.rotate_url.clone(),
        used_by: service.profiles.using_proxy(&id).len() as u32,
        last_check: record.last_check.clone(),
    }
}

/// Whether a run status means "running or about to".
pub fn is_active(status: RunStatus) -> bool {
    matches!(
        status,
        RunStatus::Starting | RunStatus::Running | RunStatus::Stopping
    )
}
