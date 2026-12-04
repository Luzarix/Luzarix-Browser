//! `profiles.clone`: settings and model (or a fresh model), and the site data on request.

use std::sync::Arc;

use lb_api::ErrorKind;
use lb_api::events::profile::ProfileAdded;
use lb_api::methods::profiles::clone::ProfileCloneParams;
use lb_api::methods::profiles::clone::ProfilesClone;
use lb_api::methods::profiles::info::ProfileInfo;
use lb_profile_schema::ProfileId;
use lb_server::{CallContext, MethodTable};

use crate::convert::{is_active, profile_info, summary_of};
use crate::errors::{error, from_store};

use crate::errors::ApiResult;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ProfilesClone, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params) }
    });
}

fn handle(
    service: &Service,
    context: &CallContext,
    params: ProfileCloneParams,
) -> ApiResult<ProfileInfo> {
    let source_id = service
        .profiles
        .resolve(&params.profile.0)
        .map_err(from_store)?;
    if is_active(service.registry.status(&source_id)) {
        return Err(error(
            ErrorKind::InvalidState,
            "stop the profile before cloning it",
        ));
    }
    let (mut profile, _) = service.profiles.get(&source_id).map_err(from_store)?;
    profile.id = ProfileId(uuid::Uuid::new_v4());
    profile.name = params.name;
    profile.revision = 1;
    if params.fresh_fingerprint {
        let request = lb_api::methods::fingerprint::generate::FingerprintRequest {
            os: Some(profile.device.os.name),
            ..Default::default()
        };
        let generated = crate::fingerprint::generate(&request)?;
        profile.device = generated.device;
        profile.noise = generated.noise;
    }
    let state = service.profiles.create(&profile).map_err(from_store)?;
    if params.copy_data {
        copy_folder(
            &service.layout.user_data(&source_id),
            &service.layout.user_data(&profile.id),
        )
        .map_err(|problem| from_store(problem.into()))?;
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
