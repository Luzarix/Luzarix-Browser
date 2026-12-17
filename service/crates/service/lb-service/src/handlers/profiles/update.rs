//! `profiles.update`: every given section replaces the stored one whole.

use std::sync::Arc;

use lb_api::ErrorKind;
use lb_api::events::profile::ProfileUpdated;
use lb_api::methods::profiles::info::ProfileInfo;
use lb_api::methods::profiles::update::ProfileUpdateParams;
use lb_api::methods::profiles::update::ProfilesUpdate;
use lb_profile_schema::Profile;
use lb_server::{CallContext, MethodTable};

use crate::convert::{is_active, profile_info, summary_of};
use crate::errors::{error, from_store};
use crate::ownership::check;

use crate::errors::ApiResult;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ProfilesUpdate, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params) }
    });
}

fn handle(
    service: &Service,
    context: &CallContext,
    params: ProfileUpdateParams,
) -> ApiResult<ProfileInfo> {
    let id = service
        .profiles
        .resolve(&params.profile.0)
        .map_err(from_store)?;
    check(context, &service.registry.creator(&id), params.force)?;
    check_locks(&params)?;
    if (params.device.is_some() || params.noise.is_some())
        && is_active(service.registry.status(&id))
    {
        return Err(error(
            ErrorKind::InvalidState,
            "stop the profile to change its device or noise",
        ));
    }
    let profile = service
        .profiles
        .update(&id, params.if_revision, |profile| apply(profile, params))
        .map_err(from_store)?;
    service.events.publish(&ProfileUpdated {
        profile: summary_of(service, &profile),
        by: Some(context.client.clone()),
    });
    let (profile, state) = service.profiles.get(&id).map_err(from_store)?;
    Ok(profile_info(service, profile, state))
}

/// Every lock must be a field path (ADR 0009).
fn check_locks(params: &ProfileUpdateParams) -> ApiResult<()> {
    let mut locks = params.locks.iter().flatten();
    match locks.find(|path| !path.is_well_formed()) {
        Some(bad) => Err(error(
            ErrorKind::InvalidParams,
            format!("locks: {} is not a field path", bad.0),
        )),
        None => Ok(()),
    }
}

/// Puts every given section in place of the stored one.
fn apply(profile: &mut Profile, params: ProfileUpdateParams) {
    if let Some(meta) = params.meta {
        profile.name = meta.name;
        profile.folder = meta.folder;
        profile.tags = meta.tags;
        profile.labels = meta.labels;
        profile.color = meta.color;
        profile.notes = meta.notes;
    }
    replace(&mut profile.device, params.device.map(|d| *d));
    replace(&mut profile.locale, params.locale);
    replace(&mut profile.network, params.network);
    replace(&mut profile.noise, params.noise);
    replace(&mut profile.behavior, params.behavior);
    replace(&mut profile.start, params.start);
    replace(&mut profile.automation, params.automation);
    replace(&mut profile.diagnostics, params.diagnostics);
    if let Some(mut locks) = params.locks {
        locks.sort();
        locks.dedup();
        profile.locks = locks;
    }
}

fn replace<T>(target: &mut T, value: Option<T>) {
    if let Some(value) = value {
        *target = value;
    }
}
