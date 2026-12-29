//! What an export takes from the store: the passport and state as stored, the data key, the proxy with its password,
//! the record of its graphics card.

use lb_api::methods::profiles::export::ExportInclude;
use lb_diag::Secret;
use lb_profile_schema::ProfileId;
use lb_store::proxies::ProxyRecord;
use lb_transfer::export::ProfileSource;
use serde::{Deserialize, Serialize};

use crate::errors::{ApiResult, from_store};
use crate::service::Service;

/// `proxy.json` of a transfer file.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProxyDocument {
    /// The proxy list entry.
    pub record: ProxyRecord,
    /// Its password.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
}

fn read(path: &std::path::Path) -> ApiResult<Vec<u8>> {
    std::fs::read(path).map_err(|e| from_store(e.into()))
}

/// The source of a stopped profile.
pub fn source(
    service: &Service,
    id: &ProfileId,
    include: &ExportInclude,
) -> ApiResult<ProfileSource> {
    let (profile, state) = service.profiles.get(id).map_err(from_store)?;
    let proxy_json = match (include.proxy, profile.network.route.proxy()) {
        (true, Some(proxy)) => proxy_document(service, proxy.0)?,
        _ => None,
    };
    Ok(ProfileSource {
        id: *id,
        name: profile.name.clone(),
        revision: profile.revision,
        highest_engine: state.highest_engine.clone(),
        profile_json: read(&service.layout.profile_file(id))?,
        state_json: read(&service.layout.state_file(id))?,
        key: service.secrets.profile_key(id).map_err(from_store)?,
        proxy_json,
        gpu_set_json: service.catalog.document(&profile.device.gpu),
        user_data: service.layout.user_data(id),
        digest: super::continuity::saved_digest(service, id),
    })
}

fn proxy_document(service: &Service, id: uuid::Uuid) -> ApiResult<Option<Secret<Vec<u8>>>> {
    let Some(record) = service
        .proxies
        .all()
        .map_err(from_store)?
        .into_iter()
        .find(|r| r.id == id)
    else {
        return Ok(None);
    };
    let password = service
        .secrets
        .proxy_password(&id.to_string())
        .map_err(from_store)?;
    let document = ProxyDocument {
        record,
        password: password.map(|p| p.expose().clone()),
    };
    Ok(Some(Secret::new(
        serde_json::to_vec(&document).unwrap_or_default(),
    )))
}
