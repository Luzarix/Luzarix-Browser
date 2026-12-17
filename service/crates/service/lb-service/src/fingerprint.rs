//! Device models for the service: the built-in catalogue, generation (statistics or "like this computer"), the
//! validator's report of a model, noise seeds.

use lb_api::ErrorKind;
use lb_api::methods::fingerprint::generate::FingerprintRequest;
use lb_catalog::Catalog;
use lb_generator::Generated;
use lb_profile_schema::device::os::OsName;
use lb_profile_schema::locale::{CountryCode, Locale};
use lb_profile_schema::network::Network;
use lb_profile_schema::profile::{ProfileFormat, ProfileName};
use lb_profile_schema::validation::ValidationReport;
use lb_profile_schema::{Device, Profile, ProfileId, ProfileState, Seed};

use crate::errors::{ApiResult, error};

/// The catalogue of this service.
pub fn catalog() -> ApiResult<&'static Catalog> {
    lb_catalog::builtin::catalog()
        .map_err(|e| error(ErrorKind::InternalError, format!("device catalogue: {e}")))
}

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
pub fn generate(request: &FingerprintRequest) -> ApiResult<Generated> {
    let catalog = catalog()?;
    let seed = seed(request)?;
    let facts = lb_platform::host::facts();
    let generated = if request.like_host {
        lb_generator::like_host(&facts, catalog, &seed)
    } else {
        let mut request = request.clone();
        request.os = request.os.or(Some(host_os()));
        lb_generator::generate(&request, &seed, catalog, false, Some(&facts))
    };
    generated.map_err(|problem| error(ErrorKind::NotSupported, problem.0))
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
    profile: &Profile,
    state: Option<&ProfileState>,
    exit_country: Option<&CountryCode>,
) -> ApiResult<ValidationReport> {
    let catalog = catalog()?;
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
    let facts = lb_platform::host::facts();
    let context = lb_validator::Context {
        profile,
        state,
        catalog,
        host_os: Some(host_os()),
        host: Some(&facts),
    };
    Ok(lb_validator::validate(&context))
}

fn empty_state(id: ProfileId) -> ProfileState {
    serde_json::from_value(
        serde_json::json!({"schema": "lbp-state/1", "profile_id": id.0, "revision": 1}),
    )
    .unwrap_or_else(|_| unreachable_state(id))
}

fn unreachable_state(id: ProfileId) -> ProfileState {
    serde_json::from_value(serde_json::json!({"schema": "lbp-state/1", "profile_id": id.0}))
        .expect("a minimal state")
}
