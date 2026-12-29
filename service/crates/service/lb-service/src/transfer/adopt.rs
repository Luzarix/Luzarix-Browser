//! Moving staged imports in: conflicts (`update` by newer revision, `copy` under a new id), a free name, the data
//! key and the proxy into this manager's stores, the importing client as creator.

use lb_api::ErrorKind;
use lb_api::events::profile::{ProfileAdded, ProfileUpdated};
use lb_api::events::proxy::ProxiesChanged;
use lb_api::methods::profiles::import::OnConflict;
use lb_api::methods::profiles::info::ProfileSummary;
use lb_diag::Secret;
use lb_profile_schema::{Profile, ProfileId};
use lb_transfer::import::StagedProfile;

use super::sources::ProxyDocument;
use crate::convert::summary_of;
use crate::errors::{ApiResult, error, from_store};
use crate::folders;
use crate::holds::Use;
use crate::names;
use crate::service::Service;

fn rewrite(staged: &StagedProfile, profile: &Profile) -> ApiResult<()> {
    let mut bytes = serde_json::to_vec_pretty(profile).unwrap_or_default();
    bytes.push(b'\n');
    std::fs::write(staged.folder.join("profile.json"), bytes).map_err(|e| from_store(e.into()))
}

fn free_name(service: &Service, profile: &mut Profile) -> bool {
    let taken = |name: &str| {
        service
            .profiles
            .resolve(name)
            .is_ok_and(|other| other != profile.id)
    };
    if !taken(&profile.name.0) {
        return false;
    }
    let mut free = (2..)
        .map(|number| names::with_ending(&profile.name.0, &format!(" ({number})")))
        .skip_while(|name| taken(name));
    profile.name.0 = free.next().unwrap_or_default();
    true
}

fn as_copy(staged: &mut StagedProfile) -> ApiResult<()> {
    let id = ProfileId(uuid::Uuid::new_v4());
    staged.profile.id = id;
    let state_path = staged.folder.join("state.json");
    let mut state: serde_json::Value = std::fs::read(&state_path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .ok_or_else(|| error(ErrorKind::TransferRejected, "state.json is broken"))?;
    state["profile_id"] = serde_json::json!(id.0);
    std::fs::write(
        &state_path,
        serde_json::to_vec_pretty(&state).unwrap_or_default(),
    )
    .map_err(|e| from_store(e.into()))?;
    let moved = staged.folder.with_file_name(id.0.to_string());
    std::fs::rename(&staged.folder, &moved).map_err(|e| from_store(e.into()))?;
    staged.folder = moved;
    Ok(())
}

/// Moves one staged profile in and tells the clients of it; None when the profile here is as new or newer
/// (`update`).
pub fn adopt(
    service: &Service,
    mut staged: StagedProfile,
    on_conflict: OnConflict,
    client: &str,
) -> ApiResult<Option<ProfileSummary>> {
    let existing = service.profiles.get(&staged.profile.id).ok();
    let replace = match (&existing, on_conflict) {
        (None, _) => false,
        (Some((here, _)), OnConflict::Update) if here.revision >= staged.profile.revision => {
            return Ok(None);
        }
        (Some(_), OnConflict::Update) => true,
        (Some(_), OnConflict::Copy) => {
            as_copy(&mut staged)?;
            false
        }
    };
    let _hold = replace
        .then(|| service.registry.hold(&staged.profile.id, Use::Change))
        .transpose()
        .map_err(|refusal| refusal.told("the profile runs here: stop it before updating it"))?;
    let mut profile = staged.profile.clone();
    // The name of a folder no rule allows stays as it came.
    let folder = folders::settled(service, profile.folder.clone());
    profile.folder = folder.unwrap_or(profile.folder);
    if free_name(service, &mut profile)
        || profile.folder != staged.profile.folder
        || profile.id != staged.profile.id
        || existing.is_some() && !replace
    {
        rewrite(&staged, &profile)?;
    }
    let adopted = service
        .profiles
        .adopt(&staged.folder, replace)
        .map_err(from_store)?;
    service
        .secrets
        .set_profile_key(&adopted.id, &staged.key)
        .map_err(from_store)?;
    if let Some(document) = &staged.gpu_set_json
        && let Err(problem) = service.catalog.carry(&adopted.device.gpu, document)
    {
        // The validator tells the user that the profile's card is unknown here.
        tracing::warn!(profile = %adopted.id.0, %problem, "the record of a profile's graphics card");
    }
    if let Some(document) = &staged.proxy_json {
        add_proxy(service, document, client)?;
    }
    service
        .registry
        .set_creator(&adopted.id, Some(client))
        .map_err(from_store)?;
    folders::keep(service, adopted.folder.as_ref(), client);
    let summary = summary_of(service, &adopted);
    publish(service, summary.clone(), replace, client);
    Ok(Some(summary))
}

/// The lists of the clients follow the events: an imported profile is new to them, or changed.
fn publish(service: &Service, profile: ProfileSummary, replaced: bool, client: &str) {
    let by = Some(client.to_string());
    if replaced {
        service.events.publish(&ProfileUpdated { profile, by });
    } else {
        service.events.publish(&ProfileAdded { profile, by });
    }
}

fn add_proxy(service: &Service, document: &Secret<Vec<u8>>, client: &str) -> ApiResult<()> {
    let proxy: ProxyDocument = serde_json::from_slice(document.expose())
        .map_err(|e| error(ErrorKind::TransferRejected, format!("proxy.json: {e}")))?;
    if service
        .proxies
        .all()
        .map_err(from_store)?
        .iter()
        .any(|r| r.id == proxy.record.id)
    {
        return Ok(());
    }
    let password = proxy.password.map(Secret::new);
    service
        .secrets
        .set_proxy_password(&proxy.record.id.to_string(), password.as_ref())
        .map_err(from_store)?;
    service.proxies.put(proxy.record).map_err(from_store)?;
    service.events.publish(&ProxiesChanged {
        by: Some(client.to_string()),
    });
    Ok(())
}
