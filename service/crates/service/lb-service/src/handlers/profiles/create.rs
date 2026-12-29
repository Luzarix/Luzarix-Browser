//! `profiles.create`.

use std::sync::Arc;

use lb_api::ErrorKind;
use lb_api::events::profile::ProfileAdded;
use lb_api::methods::profiles::create::ProfilesCreate;
use lb_api::methods::profiles::create::{DeviceSource, ProfileCreateParams};
use lb_api::methods::profiles::info::ProfileInfo;
use lb_api::methods::proxies::info::ProxyUrl;
use lb_profile_schema::network::{Network, Route};
use lb_profile_schema::profile::ProfileFormat;
use lb_profile_schema::{Profile, ProfileId};
use lb_server::{CallContext, MethodTable};

use crate::convert::{profile_info, summary_of};
use crate::errors::{error, from_store};
use crate::folders;
use crate::handlers::proxies;
use crate::names;

use crate::errors::ApiResult;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ProfilesCreate, _, _>(move |context, params| {
        let service = service.clone();
        async move {
            if matches!(params.device, DeviceSource::Generate(_)) {
                crate::own_gpu::known(&service).await;
            }
            handle(&service, &context, params)
        }
    });
}

/// `network` through the proxy of `url`, which becomes one of the list.
fn with_proxy(
    service: &Service,
    context: &CallContext,
    network: Network,
    url: Option<&ProxyUrl>,
) -> ApiResult<Network> {
    let Some(url) = url else { return Ok(network) };
    if network.route.tor().is_some() {
        let both = "a proxy_url and a way through Tor";
        return Err(error(ErrorKind::InvalidParams, both));
    }
    let route = Route::Proxy(proxies::add_url(service, url, None, Vec::new())?.id);
    proxies::announce_change(service, &context.client);
    Ok(Network { route, ..network })
}

fn handle(
    service: &Service,
    context: &CallContext,
    params: ProfileCreateParams,
) -> ApiResult<ProfileInfo> {
    let name = names::of_profile("meta.name", &params.meta.name)?;
    let locks = super::locks::checked(params.locks)?;
    let folder = folders::settled(service, params.meta.folder)?;
    let network = with_proxy(service, context, params.network, params.proxy_url.as_ref())?;
    let (device, noise) = match params.device {
        DeviceSource::Model(device) => {
            let seed = crate::fingerprint::seed(&Default::default())?;
            (*device, lb_generator::steps::seeds::noise(&seed))
        }
        DeviceSource::Generate(request) => {
            let route = &network.route;
            let generated = crate::fingerprint::generate_distinct(service, &request, route)?;
            (generated.device, generated.noise)
        }
    };
    let profile = Profile {
        schema: ProfileFormat::Lbp1,
        id: ProfileId(uuid::Uuid::new_v4()),
        name,
        labels: params.meta.labels,
        folder,
        tags: params.meta.tags,
        color: params.meta.color,
        notes: params.meta.notes,
        revision: 1,
        device,
        locale: params.locale,
        network,
        noise,
        behavior: params.behavior,
        start: params.start,
        automation: params.automation,
        diagnostics: Default::default(),
        locks,
    };
    let state = service.profiles.create(&profile).map_err(from_store)?;
    folders::keep(service, profile.folder.as_ref(), &context.client);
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
