//! What `contexts.open` carries: the resolved model, the route, the data key, folders and settings.
//!
//! Until the catalogue (stage B2) and the gateway (stage B3) exist, catalogue documents carry only their reference,
//! `auto` locale values fall back to `en-US` / `UTC`, and the route points at a closed port.

use lb_control::contexts::ContextOpenParams;
use lb_control::model::{CatalogDocument, EngineModel};
use lb_control::route::{ContextPaths, ContextSettings, DataKey, NetworkRoute};
use lb_profile_schema::device::keyboard::KeyboardLayout;
use lb_profile_schema::geolocation::Geolocation;
use lb_profile_schema::locale::{LanguageList, LanguageTag, TimeZoneName};
use lb_profile_schema::network::WebRtcMode;
use lb_profile_schema::resolved::WebRtcEffective;
use lb_profile_schema::{Profile, ProfileId, ProfileState};
use serde_json::json;

use super::StartRequest;
use crate::errors::{ApiResult, from_store};
use crate::service::Service;

/// The params of `contexts.open` for a profile.
pub(crate) fn open_params(
    service: &Service,
    id: &ProfileId,
    request: &StartRequest,
) -> ApiResult<ContextOpenParams> {
    let (profile, state) = service.profiles.get(id).map_err(from_store)?;
    let key = service.secrets.profile_key(id).map_err(from_store)?;
    let settings = ContextSettings {
        window_mode: request.window_mode.unwrap_or(profile.start.window_mode),
        restore_session: profile.start.restore_session,
        urls: profile.start.urls.clone(),
        extensions: profile.start.extensions.clone(),
        blocking: profile.network.blocking,
        system_clipboard: false,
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
    let gateway = std::net::SocketAddr::from(([127, 0, 0, 1], 9));
    let network = NetworkRoute {
        gateway,
        token: id.0.to_string(),
    };
    Ok(ContextOpenParams {
        profile: *id,
        model: Box::new(engine_model(&profile, &state)),
        network,
        data_key: DataKey(*key.expose()),
        paths,
        settings,
    })
}

fn engine_model(profile: &Profile, state: &ProfileState) -> EngineModel {
    let resolved = &state.resolved;
    let languages = profile
        .locale
        .languages
        .value()
        .cloned()
        .or_else(|| resolved.languages.clone())
        .unwrap_or_else(|| {
            LanguageList(vec![LanguageTag("en-US".into()), LanguageTag("en".into())])
        });
    let keyboard = profile
        .device
        .keyboard
        .value()
        .cloned()
        .or_else(|| resolved.keyboard.clone())
        .unwrap_or_else(|| layout_of(&languages.0[0]));
    let geolocation = match profile.locale.geolocation {
        Geolocation::Fixed(coordinates) => Some(coordinates),
        Geolocation::Mode(lb_profile_schema::geolocation::GeolocationMode::Block) => None,
        Geolocation::Mode(_) => resolved.geolocation,
    };
    let device = &profile.device;
    EngineModel {
        device: device.clone(),
        gpu: CatalogDocument(json!({"set": device.gpu})),
        fonts: device.user_fonts.clone(),
        voices: CatalogDocument(json!({"set": device.voices})),
        languages,
        timezone: profile
            .locale
            .timezone
            .value()
            .cloned()
            .or_else(|| resolved.timezone.clone())
            .unwrap_or_else(|| TimeZoneName("UTC".into())),
        geolocation,
        keyboard,
        noise: profile.noise.clone(),
        behavior: profile.behavior,
        webrtc: webrtc(profile.network.webrtc, resolved.webrtc),
        public_ips: resolved
            .exit
            .as_ref()
            .map(|e| e.ips.clone())
            .unwrap_or_default(),
        quic: resolved.quic.unwrap_or(false),
        disabled_surfaces: profile.diagnostics.disabled_surfaces.clone(),
    }
}

fn webrtc(mode: WebRtcMode, resolved: Option<WebRtcEffective>) -> WebRtcEffective {
    match mode {
        WebRtcMode::ProxyUdp => WebRtcEffective::ProxyUdp,
        WebRtcMode::TcpOnly => WebRtcEffective::TcpOnly,
        WebRtcMode::Disabled => WebRtcEffective::Disabled,
        WebRtcMode::Direct => WebRtcEffective::Direct,
        WebRtcMode::Auto => resolved.unwrap_or(WebRtcEffective::TcpOnly),
    }
}

/// The layout of a language with a region (`de-DE`); `en-US` otherwise.
fn layout_of(language: &LanguageTag) -> KeyboardLayout {
    let tag = &language.0;
    let region = tag.split('-').nth(1).filter(|r| r.len() == 2);
    KeyboardLayout(if region.is_some() {
        tag.clone()
    } else {
        "en-US".into()
    })
}
