//! API views of stored data.

use lb_api::methods::profiles::info::{ProfileInfo, ProfileSummary, RunStatus};
use lb_api::methods::proxies::info::ProxyInfo;
use lb_profile_schema::network::ProxyId;
use lb_profile_schema::profile::{FolderName, ProfileName, Tag};
use lb_profile_schema::{Profile, ProfileState};
use lb_store::profiles::index::ProfileRow;
use lb_store::proxies::ProxyRecord;

use crate::proxy_url::protocol;
use crate::service::Service;

/// `profiles.get` view of a profile.
pub fn profile_info(service: &Service, profile: Profile, state: ProfileState) -> ProfileInfo {
    let id = profile.id;
    let status = service.registry.status(&profile.id);
    let creator = service.registry.creator(&profile.id);
    let (engine, started_by) = service.runtime.describe(&profile.id);
    let cdp_url = service.cdp.url(&profile.id);
    ProfileInfo {
        profile,
        state,
        status,
        creator,
        engine,
        started_by,
        error: None,
        cdp_url,
        continuity: crate::transfer::continuity::report(service, &id),
    }
}

/// A list row from the index.
pub fn summary(service: &Service, row: &ProfileRow) -> ProfileSummary {
    ProfileSummary {
        id: row.id,
        name: ProfileName(row.name.clone()),
        folder: row.folder.clone().map(FolderName),
        tags: row.tags.iter().cloned().map(Tag).collect(),
        labels: row.labels.clone(),
        color: row.color,
        os: row.os,
        proxy: row.proxy,
        status: service.registry.status(&row.id),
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
