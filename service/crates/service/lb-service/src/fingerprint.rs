//! Device models for the service: generation (statistics or "like this computer"), the validator's report of a model,
//! seeds.

use lb_api::ErrorKind;
use lb_api::methods::fingerprint::generate::FingerprintRequest;
use lb_catalog::Catalog;
use lb_generator::Generated;
use lb_profile_schema::device::look::Look;
use lb_profile_schema::device::os::OsName;
use lb_profile_schema::locale::{CountryCode, Locale};
use lb_profile_schema::network::{Network, ProxyId};
use lb_profile_schema::profile::{ProfileFormat, ProfileName};
use lb_profile_schema::validation::ValidationReport;
use lb_profile_schema::{Device, Profile, ProfileId, ProfileState, Seed};

use crate::errors::{ApiResult, error};
use crate::service::Service;

/// The request's seed, or a fresh random one.
pub fn seed(request: &FingerprintRequest) -> ApiResult<Seed> {
    if let Some(seed) = &request.seed {
        return Ok(seed.clone());
    }
    let mut bytes = [0u8; Seed::LEN];
    getrandom::fill(&mut bytes).map_err(|e| error(ErrorKind::InternalError, e.to_string()))?;
    Ok(Seed::from_bytes(bytes))
}

/// The OS of this computer.
pub fn host_os() -> OsName {
    if cfg!(target_os = "macos") {
        OsName::Macos
    } else {
        OsName::Windows
    }
}

/// A model for `request`: from the statistics, or this computer's values with `like_host`.
fn generate(
    service: &Service,
    catalog: &Catalog,
    request: &FingerprintRequest,
) -> ApiResult<Generated> {
    let seed = seed(request)?;
    let facts = lb_platform::host::recent_facts();
    let generated = if request.like_host {
        lb_generator::like_host(&facts, catalog, &seed)
    } else {
        let mut request = request.clone();
        request.os = request.os.or(Some(host_os()));
        lb_generator::generate(&request, &seed, catalog, false, Some(&facts))
    };
    generated.map_err(|problem| error(lacking(service, catalog), problem.0))
}

/// What a model that could not be made lacks: an engine to read the computer's card with, or nothing can be done.
fn lacking(service: &Service, catalog: &Catalog) -> ErrorKind {
    let engine = service.runtime.engines.resolve(&Default::default());
    match catalog.own.is_none() && engine.is_err() {
        true => ErrorKind::EngineUnavailable,
        false => ErrorKind::NotSupported,
    }
}

/// A model for a new profile behind `proxy` (`None`: this computer's own address) that no site takes for a computer of
/// the profiles that are there, as long as there are such models. The graphics card has to be known first
/// ([`crate::own_gpu::known`]).
pub fn generate_distinct(
    service: &Service,
    request: &FingerprintRequest,
    proxy: Option<&ProxyId>,
) -> ApiResult<Generated> {
    let catalog = service.catalog.current();
    let draw = || generate(service, &catalog, request);
    if request.seed.is_some() || request.like_host {
        return draw();
    }
    lb_generator::distinct(draw, |look| service.profiles.twins(look, proxy, None))
}

/// A profile around a model, for the validator.
pub fn shell(device: Device, locale: Option<Locale>, network: Option<Network>) -> Profile {
    Profile {
        schema: ProfileFormat::Lbp1,
        id: ProfileId(uuid::Uuid::nil()),
        name: ProfileName("check".into()),
        labels: Default::default(),
        folder: None,
        tags: Vec::new(),
        color: None,
        notes: String::new(),
        revision: 1,
        device,
        locale: locale.unwrap_or_default(),
        network: network.unwrap_or_default(),
        noise: lb_generator::steps::seeds::noise(&Seed::from_bytes([0; Seed::LEN])),
        behavior: Default::default(),
        start: Default::default(),
        automation: Default::default(),
        diagnostics: Default::default(),
        locks: Vec::new(),
    }
}

/// The validator's report of a profile, with the exit country when known.
pub fn report(
    service: &Service,
    profile: &Profile,
    state: Option<&ProfileState>,
    exit_country: Option<&CountryCode>,
) -> ApiResult<ValidationReport> {
    let catalog = service.catalog.current();
    let resolved = exit_country.map(|country| {
        let mut state = state.cloned().unwrap_or_else(|| empty_state(profile.id));
        let udp = state.resolved.exit.as_ref().is_none_or(|exit| exit.udp);
        state.resolved.exit = Some(lb_profile_schema::resolved::Exit {
            ips: Vec::new(),
            country: country.clone(),
            city: None,
            udp,
        });
        state
    });
    let state = resolved.as_ref().or(state);
    let facts = lb_platform::host::recent_facts();
    let proxy = profile.network.proxy.as_ref();
    let look = Look::of(&profile.device);
    let context = lb_validator::Context {
        profile,
        state,
        catalog: &catalog,
        host_os: Some(host_os()),
        host: Some(&facts),
        twins: service.profiles.twins(&look, proxy, Some(&profile.id)),
    };
    Ok(lb_validator::validate(&context))
}

/// The state of a profile that never ran.
pub(crate) fn empty_state(id: ProfileId) -> ProfileState {
    serde_json::from_value(
        serde_json::json!({"schema": "lbp-state/1", "profile_id": id.0, "revision": 1}),
    )
    .unwrap_or_else(|_| unreachable_state(id))
}

fn unreachable_state(id: ProfileId) -> ProfileState {
    serde_json::from_value(serde_json::json!({"schema": "lbp-state/1", "profile_id": id.0}))
        .expect("a minimal state")
}
