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
use lb_engine_store::store::engines_managed;
use lb_engine_store::versions::older;
use lb_extensions::Package;
use lb_profile_schema::{EngineVersion, ProfileId, ProfileState};
use lb_server::{CallContext, MethodTable};
use lb_transfer::import::{Opened, StagedProfile, unpack};

use crate::default_extension;
use crate::errors::{ApiResult, error, from_store};
use crate::service::Service;
use crate::transfer::adopt::adopt;
use crate::transfer::continuity::{Expected, expect};
use crate::transfer::progress::hundredths;
use crate::transfer::sources::ProxyDocument;
use crate::transfer::{from_transfer, identity, scratch};
use crate::updates::{Wanted, install_release};

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ProfilesImport, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params).await }
    });
}

/// Whether no installed release may run a profile that ran on `needed` (which one it gets depends on its id, whether
/// there is one does not).
pub(crate) fn needs_engine(service: &Service, needed: &EngineVersion) -> bool {
    let known = needed.parts().is_some_and(|parts| parts != [0; 4]);
    let installs = service.runtime.engines.installs();
    let anybody = ProfileId(uuid::Uuid::nil());
    let rollout = crate::updates::rollout(service);
    let served = rollout.choose(&installs, &anybody, Some(needed)).is_ok();
    known && engines_managed() && !served
}

/// Updates the engine before the profiles come in (sites must never see Chrome get younger).
async fn engine_for(service: &Arc<Service>, needed: &EngineVersion) -> Option<EngineVersion> {
    if !needs_engine(service, needed) {
        return None;
    }
    let wanted = Wanted::Latest { used: Some(needed) };
    match install_release(service, wanted).await {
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

/// Extensions from somebody else's hands stay off until the recipient confirms them; the one every Chrome has stays on,
/// as the service's own copy.
fn settle_extensions(
    staged: &mut StagedProfile,
    confirmed: bool,
    own: Option<&Package>,
) -> ApiResult<()> {
    let before = staged.profile.start.extensions.clone();
    let user_data = staged.folder.join("user-data");
    default_extension::keep_in_import(&mut staged.profile, &user_data, confirmed, own);
    if staged.profile.start.extensions == before {
        return Ok(());
    }
    let bytes = serde_json::to_vec_pretty(&staged.profile).unwrap_or_default();
    std::fs::write(staged.folder.join("profile.json"), bytes).map_err(|e| from_store(e.into()))
}

/// Moves the unpacked profiles in, one after another; an error ends it at that profile.
fn take_in(
    service: &Service,
    opened: &Opened,
    staged: Vec<StagedProfile>,
    (enable_extensions, on_conflict): (bool, OnConflict),
    own: Option<&Package>,
    client: &str,
) -> ApiResult<Vec<ProfileSummary>> {
    let mut profiles = Vec::new();
    for mut profile in staged {
        settle_extensions(&mut profile, enable_extensions, own)?;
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
            let own = default_extension::package(service).await;
            take_in(
                service,
                &opened,
                staged,
                rules,
                own.as_ref(),
                &context.client,
            )
            .map(|profiles| ImportResult {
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
