//! `profiles.clone`: settings and model (or a fresh model), and the site data on request.

use std::sync::Arc;

use lb_api::ErrorKind;
use lb_api::events::profile::ProfileAdded;
use lb_api::methods::profiles::clone::ProfileCloneParams;
use lb_api::methods::profiles::clone::ProfilesClone;
use lb_api::methods::profiles::info::ProfileInfo;
use lb_extensions::inherit::inherit;
use lb_profile_schema::{Profile, ProfileId};
use lb_server::{CallContext, MethodTable};

use crate::convert::{profile_info, summary_of};
use crate::errors::{error, from_store};
use crate::extensions::from_extension;
use crate::holds::Use;
use crate::names;

use crate::errors::ApiResult;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ProfilesClone, _, _>(move |context, params| {
        let service = service.clone();
        async move {
            if params.fresh_fingerprint {
                crate::own_gpu::known(&service).await;
            }
            // A copy of the data of a big profile takes a while.
            tokio::task::spawn_blocking(move || handle(&service, &context, params))
                .await
                .map_err(|e| error(ErrorKind::InternalError, e.to_string()))?
        }
    });
}

fn handle(
    service: &Service,
    context: &CallContext,
    params: ProfileCloneParams,
) -> ApiResult<ProfileInfo> {
    let name = names::of_profile("name", &params.name)?;
    let source_id = service
        .profiles
        .resolve(&params.profile.0)
        .map_err(from_store)?;
    let _hold = service
        .registry
        .hold(&source_id, Use::Read)
        .map_err(|refusal| refusal.told("stop the profile before cloning it"))?;
    let (mut profile, _) = service.profiles.get(&source_id).map_err(from_store)?;
    profile.id = ProfileId(uuid::Uuid::new_v4());
    profile.name = name;
    profile.revision = 1;
    if params.fresh_fingerprint {
        let request = lb_api::methods::fingerprint::generate::FingerprintRequest {
            os: Some(profile.device.os.name),
            ..Default::default()
        };
        let generated = crate::fingerprint::generate_distinct(
            service,
            &request,
            profile.network.proxy.as_ref(),
        )?;
        profile.device = generated.device;
        profile.noise = generated.noise;
    }
    // The clone is listed before its data is there: it starts when they are.
    let _whole = service
        .registry
        .hold(&profile.id, Use::Change)
        .map_err(|refusal| refusal.told("the clone runs"))?;
    let state = service.profiles.create(&profile).map_err(from_store)?;
    if params.copy_data {
        copy_folder(
            &service.layout.user_data(&source_id),
            &service.layout.user_data(&profile.id),
        )
        .map_err(|problem| from_store(problem.into()))?;
    } else {
        inherit_extensions(service, &source_id, &mut profile)?;
    }
    service
        .registry
        .set_creator(&profile.id, Some(&context.client))
        .map_err(from_store)?;
    service.events.publish(&ProfileAdded {
        profile: summary_of(service, &profile),
        by: Some(context.client.clone()),
    });
    Ok(profile_info(service, profile, state))
}

/// The clone has the extensions of its source, without their data and with ids of its own where the source's were
/// made for it.
fn inherit_extensions(service: &Service, source: &ProfileId, clone: &mut Profile) -> ApiResult<()> {
    let (from, to) = (
        service.layout.user_data(source),
        service.layout.user_data(&clone.id),
    );
    let ids =
        inherit((source, from.as_path()), (&clone.id, to.as_path())).map_err(from_extension)?;
    let on = &clone.start.extensions;
    let on: Vec<_> = ids
        .into_iter()
        .filter(|(there, _)| on.contains(there))
        .map(|(_, here)| here)
        .collect();
    if on != clone.start.extensions {
        let change = |profile: &mut Profile| profile.start.extensions = on;
        *clone = service
            .profiles
            .update(&clone.id, None, change)
            .map_err(from_store)?;
    }
    Ok(())
}

fn copy_folder(from: &std::path::Path, to: &std::path::Path) -> std::io::Result<()> {
    if !from.exists() {
        return Ok(());
    }
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_folder(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}
