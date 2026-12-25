//! `profiles.import`: checks a transfer file, updates the engine when the file needs a newer one, unpacks it into a
//! staging folder inside `profiles/` and moves each profile in by a rename; on any error nothing remains. Each
//! profile carries the sender's digest and network into its first start.

use std::path::Path;
use std::sync::Arc;

use lb_api::ErrorKind;
use lb_api::events::profile::ProfileImportProgress;
use lb_api::methods::profiles::import::{ImportParams, ImportResult, OnConflict, ProfilesImport};
use lb_api::methods::profiles::info::ProfileSummary;
use lb_diag::Secret;
use lb_engine_store::versions::older;
use lb_profile_schema::{EngineVersion, ProfileState};
use lb_server::{CallContext, MethodTable};
use lb_transfer::import::{Opened, StagedProfile, unpack};

use crate::errors::{ApiResult, error, from_store};
use crate::service::Service;
use crate::transfer::adopt::adopt;
use crate::transfer::continuity::{Expected, expect};
use crate::transfer::progress::hundredths;
use crate::transfer::sources::ProxyDocument;
use crate::transfer::{from_transfer, identity, scratch};

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ProfilesImport, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params).await }
    });
}

/// Whether this service picks engines itself (no single development executable for every profile).
fn engines_managed() -> bool {
    std::env::var_os(lb_engine_store::EXECUTABLE_OVERRIDE).is_none()
}

/// The newest installed release when it is older than `needed`.
pub(crate) fn needs_engine(service: &Service, needed: &EngineVersion) -> bool {
    let known = needed.parts().is_some_and(|parts| parts != [0; 4]);
    let newest = service.runtime.engines.newest_release().map(|i| i.version);
    known && engines_managed() && newest.is_none_or(|v| older(&v, needed))
}

/// Updates the engine before the profiles come in (sites must never see Chrome get younger).
async fn engine_for(service: &Arc<Service>, needed: &EngineVersion) -> Option<EngineVersion> {
    if !needs_engine(service, needed) {
        return None;
    }
    match crate::updates::install_release(service, None).await {
        Ok(info) if !older(&info.version, needed) => Some(info.version),
        Ok(info) => {
            tracing::warn!(installed = %info.version.0, needed = %needed.0, "the channel has no engine new enough");
            None
        }
        Err(problem) => {
            tracing::warn!(%problem, needed = %needed.0, "the engine could not be updated before an import");
            None
        }
    }
}

fn expected(opened: &Opened, staged: &StagedProfile) -> Expected {
    let proxy = staged.proxy_json.as_ref().and_then(|document| {
        let proxy: ProxyDocument = serde_json::from_slice(document.expose()).ok()?;
        Some(format!(
            "{}://{}:{}",
            proxy.record.protocol, proxy.record.host, proxy.record.port
        ))
    });
    let state: Option<ProfileState> = std::fs::read(staged.folder.join("state.json"))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok());
    Expected {
        digest: opened.manifest.digests.get(&staged.profile.id).cloned(),
        proxy,
        exit_country: state.and_then(|s| s.resolved.exit.map(|exit| exit.country.0)),
    }
}

/// Extensions from somebody else's hands stay off until the recipient confirms them.
fn extensions_off(staged: &mut StagedProfile) -> ApiResult<()> {
    if staged.profile.start.extensions.is_empty() {
        return Ok(());
    }
    staged.profile.start.extensions.clear();
    let bytes = serde_json::to_vec_pretty(&staged.profile).unwrap_or_default();
    std::fs::write(staged.folder.join("profile.json"), bytes).map_err(|e| from_store(e.into()))
}

/// Moves the unpacked profiles in, one after another; an error ends it at that profile.
fn take_in(
    service: &Service,
    opened: &Opened,
    staged: Vec<StagedProfile>,
    (enable_extensions, on_conflict): (bool, OnConflict),
    client: &str,
) -> ApiResult<Vec<ProfileSummary>> {
    let mut profiles = Vec::new();
    for mut profile in staged {
        if !enable_extensions {
            extensions_off(&mut profile)?;
        }
        expect(&profile.folder, &expected(opened, &profile));
        profiles.extend(adopt(service, profile, on_conflict, client)?);
    }
    Ok(profiles)
}

async fn handle(
    service: &Arc<Service>,
    context: &CallContext,
    params: ImportParams,
) -> ApiResult<ImportResult> {
    let key = identity(service)?;
    let password = params.password.map(Secret::new);
    let staging = scratch(service, "import");
    let (path, folder, events) = (params.path.clone(), staging.clone(), service.events.clone());
    let unpacked = tokio::task::spawn_blocking(move || {
        let progress = hundredths(|done, total| {
            events.publish(&ProfileImportProgress {
                path: path.clone(),
                done_bytes: done,
                total_bytes: Some(total),
            });
        });
        unpack(
            Path::new(&path.0),
            &key,
            password.as_ref(),
            &folder,
            progress,
        )
    })
    .await
    .map_err(|e| error(ErrorKind::InternalError, e.to_string()));
    let result = match unpacked {
        Ok(Ok((opened, staged))) => {
            let engine_installed = engine_for(service, &opened.manifest.min_engine).await;
            let rules = (params.enable_extensions, params.on_conflict);
            take_in(service, &opened, staged, rules, &context.client).map(|profiles| ImportResult {
                profiles,
                engine_installed,
            })
        }
        Ok(Err(problem)) => Err(from_transfer(problem)),
        Err(problem) => Err(problem),
    };
    let _ = std::fs::remove_dir_all(&staging);
    result
}
