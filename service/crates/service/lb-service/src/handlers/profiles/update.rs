//! `profiles.update`: every given section replaces the stored one whole.

use std::sync::Arc;

use lb_api::events::profile::ProfileUpdated;
use lb_api::methods::profiles::info::ProfileInfo;
use lb_api::methods::profiles::update::ProfileUpdateParams;
use lb_api::methods::profiles::update::ProfilesUpdate;
use lb_profile_schema::Profile;
use lb_server::{CallContext, MethodTable};

use crate::convert::{profile_info, summary_of};
use crate::errors::from_store;
use crate::folders;
use crate::holds::Use;
use crate::names;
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
    mut params: ProfileUpdateParams,
) -> ApiResult<ProfileInfo> {
    let id = service
        .profiles
        .resolve(&params.profile.0)
        .map_err(from_store)?;
    check(context, &service.registry.creator(&id), params.force)?;
    params.locks = params.locks.map(super::locks::checked).transpose()?;
    if let Some(meta) = &mut params.meta {
        // One that is stored already stays as it is.
        if meta.name != service.profiles.get(&id).map_err(from_store)?.0.name {
            meta.name = names::of_profile("meta.name", &meta.name)?;
        }
        meta.folder = folders::settled(service, meta.folder.take())?;
    }
    let _hold = (params.device.is_some() || params.noise.is_some())
        .then(|| service.registry.hold(&id, Use::Change))
        .transpose()
        .map_err(|refusal| refusal.told("stop the profile to change its device or noise"))?;
    let profile = service
        .profiles
        .update(&id, params.if_revision, |profile| apply(profile, params))
        .map_err(from_store)?;
    folders::keep(service, profile.folder.as_ref(), &context.client);
    service.events.publish(&ProfileUpdated {
        profile: summary_of(service, &profile),
        by: Some(context.client.clone()),
    });
    let (profile, state) = service.profiles.get(&id).map_err(from_store)?;
    Ok(profile_info(service, profile, state))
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
    replace(&mut profile.locks, params.locks);
}

fn replace<T>(target: &mut T, value: Option<T>) {
    if let Some(value) = value {
        *target = value;
    }
}
