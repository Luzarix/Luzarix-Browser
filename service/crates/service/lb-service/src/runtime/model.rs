//! What `contexts.open` carries: the resolved model, the route, the data key, folders and settings.
//!
//! The catalogue sets go to the engine expanded (`model_sets`). `auto` locale values fall back to `en-US` / `UTC`. The
//! route is the run's gateway listener and token.

use lb_catalog::Catalog;
use lb_control::contexts::ContextOpenParams;
use lb_control::model::EngineModel;
use lb_control::route::{ContextPaths, ContextSettings, DataKey, NetworkRoute};
use lb_extensions::pending::Pending;
use lb_profile_schema::device::keyboard::KeyboardLayout;
use lb_profile_schema::geolocation::Geolocation;
use lb_profile_schema::locale::{LanguageList, LanguageTag, TimeZoneName};
use lb_profile_schema::network::{Network, QuicMode, WebRtcMode};
use lb_profile_schema::resolved::{Resolved, WebRtcEffective};
use lb_profile_schema::start::WindowMode;
use lb_profile_schema::{EngineVersion, Profile, ProfileId, ProfileState};

use super::{StartRequest, model_sets};
use crate::errors::{ApiResult, from_store};
use crate::service::Service;

/// The params of `contexts.open` for a profile in the engine of version `engine`.
pub(crate) fn open_params(
    service: &Service,
    id: &ProfileId,
    request: &StartRequest,
    engine: &EngineVersion,
    network: NetworkRoute,
) -> ApiResult<ContextOpenParams> {
    let (profile, state) = service.profiles.get(id).map_err(from_store)?;
    let key = service.secrets.profile_key(id).map_err(from_store)?;
    let window_mode = request.window_mode.unwrap_or(profile.start.window_mode);
    let settings = ContextSettings {
        window_mode,
        restore_session: profile.start.restore_session,
        urls: profile.start.urls.clone(),
        extensions: profile.start.extensions.clone(),
        extension_changes: Pending::of(&service.layout.user_data(id)).changes(),
        blocking: profile.network.blocking,
        system_clipboard: window_mode == WindowMode::Visible,
    };
    let paths = ContextPaths {
        user_data: service.layout.user_data(id).to_string_lossy().into_owned(),
        downloads: service
            .layout
            .profile(id)
            .join("downloads")
            .to_string_lossy()
            .into_owned(),
    };
    let mut model = engine_model(&service.catalog.current(), &profile, &state);
    if let Some(card) = service.catalog.as_read(&profile.device.gpu, engine) {
        model.gpu = model_sets::document_of(&card);
    }
    Ok(ContextOpenParams {
        profile: *id,
        model: Box::new(model),
        network,
        data_key: DataKey(*key.expose()),
        paths,
        settings,
    })
}

/// The model of a profile: its sets out of `catalog`, its `auto` values out of `state`.
pub(crate) fn engine_model(
    catalog: &Catalog,
    profile: &Profile,
    state: &ProfileState,
) -> EngineModel {
    let resolved = &state.resolved;
    let languages = languages_of(profile, resolved);
    let keyboard = keyboard_of(profile, resolved);
    let geolocation = match profile.locale.geolocation {
        Geolocation::Fixed(coordinates) => Some(coordinates),
        Geolocation::Mode(lb_profile_schema::geolocation::GeolocationMode::Block) => None,
        Geolocation::Mode(_) => resolved.geolocation,
    };
    let device = &profile.device;
    EngineModel {
        device: device.clone(),
        gpu: model_sets::gpu_document(catalog, device),
        fonts: model_sets::font_families(catalog, device),
        voices: model_sets::voice_document(catalog, device),
        languages,
        timezone: profile
            .locale
            .timezone
            .value()
            .cloned()
            .or_else(|| resolved.timezone.clone())
            .unwrap_or_else(|| TimeZoneName("UTC".into())),
        geolocation,
        keyboard_keys: model_sets::keyboard_document(catalog, device.os.name, &keyboard),
        keyboard,
        noise: profile.noise.clone(),
        behavior: profile.behavior,
        webrtc: webrtc(&profile.network),
        public_ips: resolved
            .exit
            .as_ref()
            .map(|e| e.ips.clone())
            .unwrap_or_default(),
        quic: quic(profile.network.quic, resolved),
        disabled_surfaces: profile.diagnostics.disabled_surfaces.clone(),
    }
}

fn languages_of(profile: &Profile, resolved: &Resolved) -> LanguageList {
    let set = profile.locale.languages.value().cloned();
    set.or_else(|| resolved.languages.clone())
        .unwrap_or_else(|| {
            LanguageList(vec![LanguageTag("en-US".into()), LanguageTag("en".into())])
        })
}

/// The keyboard layout in effect: the profile's, the pinned one, or that of its first language.
pub(crate) fn keyboard_of(profile: &Profile, resolved: &Resolved) -> KeyboardLayout {
    let set = profile.device.keyboard.value().cloned();
    set.or_else(|| resolved.keyboard.clone())
        .unwrap_or_else(|| {
            let first = &languages_of(profile, resolved).0[0];
            KeyboardLayout(lb_locale::countries::keyboard_of_language(&first.0).into())
        })
}

/// The mode in effect. `auto` is Chrome's own default on every route: one without UDP is to the engine what a network
/// that blocks UDP is to Chrome, which still shows its host candidate there. `direct` belongs to a direct route: on any
/// other one nothing goes past it.
fn webrtc(network: &Network) -> WebRtcEffective {
    match network.webrtc {
        WebRtcMode::Auto | WebRtcMode::ProxyUdp => WebRtcEffective::ProxyUdp,
        WebRtcMode::TcpOnly => WebRtcEffective::TcpOnly,
        WebRtcMode::Disabled => WebRtcEffective::Disabled,
        WebRtcMode::Direct if network.route.is_direct() => WebRtcEffective::Direct,
        WebRtcMode::Direct => WebRtcEffective::ProxyUdp,
    }
}

/// Whether the engine speaks QUIC: as Chrome, unless the route is known to carry no UDP.
fn quic(mode: QuicMode, resolved: &Resolved) -> bool {
    let udp = resolved.exit.as_ref().map(|exit| exit.udp);
    mode == QuicMode::Auto && resolved.quic.or(udp).unwrap_or(true)
}

#[cfg(test)]
mod golden;

#[cfg(test)]
mod tests {
    use lb_profile_schema::network::{Route, TorRoute};

    use super::*;

    #[test]
    fn quic_is_on_unless_the_route_carries_no_udp() {
        let mut resolved = Resolved::default();
        assert!(quic(QuicMode::Auto, &resolved));
        assert!(!quic(QuicMode::Disabled, &resolved));
        for udp in [false, true] {
            let exit = serde_json::json!({"ips": [], "country": "SE", "udp": udp});
            resolved.exit = serde_json::from_value(exit).ok();
            assert_eq!(quic(QuicMode::Auto, &resolved), udp);
        }
        resolved.quic = Some(false);
        assert!(!quic(QuicMode::Auto, &resolved));
    }

    #[test]
    fn auto_webrtc_is_chromes_default() {
        let on = |route: Route, webrtc: WebRtcMode| Network {
            route,
            webrtc,
            ..Network::default()
        };
        let direct = |mode| webrtc(&on(Route::Direct, mode));
        assert_eq!(direct(WebRtcMode::Auto), WebRtcEffective::ProxyUdp);
        assert_eq!(direct(WebRtcMode::TcpOnly), WebRtcEffective::TcpOnly);
        assert_eq!(direct(WebRtcMode::Disabled), WebRtcEffective::Disabled);
        assert_eq!(direct(WebRtcMode::Direct), WebRtcEffective::Direct);
        let tor = Route::Tor(TorRoute::default());
        let past = webrtc(&on(tor, WebRtcMode::Direct));
        assert_eq!(past, WebRtcEffective::ProxyUdp, "nothing goes past a route");
    }
}
