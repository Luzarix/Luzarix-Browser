//! What `contexts.open` carries: the resolved model, the route, the data key, folders and settings.
//!
//! The catalogue sets go to the engine expanded (`model_sets`). `auto` locale values fall back to `en-US` / `UTC`. The
//! route is the run's gateway listener and token.

use lb_control::contexts::ContextOpenParams;
use lb_control::model::EngineModel;
use lb_control::route::{ContextPaths, ContextSettings, DataKey, NetworkRoute};
use lb_extensions::pending::Pending;
use lb_profile_schema::device::keyboard::KeyboardLayout;
use lb_profile_schema::geolocation::Geolocation;
use lb_profile_schema::locale::{LanguageList, LanguageTag, TimeZoneName};
use lb_profile_schema::network::{QuicMode, WebRtcMode};
use lb_profile_schema::resolved::{Resolved, WebRtcEffective};
use lb_profile_schema::start::WindowMode;
use lb_profile_schema::{Profile, ProfileId, ProfileState};

use super::{StartRequest, model_sets};
use crate::errors::{ApiResult, from_store};
use crate::service::Service;

/// The params of `contexts.open` for a profile.
pub(crate) fn open_params(
    service: &Service,
    id: &ProfileId,
    request: &StartRequest,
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
        gpu: model_sets::gpu_document(device),
        fonts: model_sets::font_families(device),
        voices: model_sets::voice_document(device),
        languages,
        timezone: profile
            .locale
            .timezone
            .value()
            .cloned()
            .or_else(|| resolved.timezone.clone())
            .unwrap_or_else(|| TimeZoneName("UTC".into())),
        geolocation,
        keyboard_keys: model_sets::keyboard_document(device.os.name, &keyboard),
        keyboard,
        noise: profile.noise.clone(),
        behavior: profile.behavior,
        webrtc: webrtc(profile.network.webrtc, resolved),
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

/// The mode in effect; `auto` is the pinned one, or follows the exit's UDP for a profile pinned before the mode was.
fn webrtc(mode: WebRtcMode, resolved: &Resolved) -> WebRtcEffective {
    match mode {
        WebRtcMode::ProxyUdp => WebRtcEffective::ProxyUdp,
        WebRtcMode::TcpOnly => WebRtcEffective::TcpOnly,
        WebRtcMode::Disabled => WebRtcEffective::Disabled,
        WebRtcMode::Direct => WebRtcEffective::Direct,
        WebRtcMode::Auto => resolved
            .webrtc
            .or_else(|| {
                resolved
                    .exit
                    .as_ref()
                    .map(|exit| super::geo::auto_webrtc(exit.udp))
            })
            .unwrap_or(WebRtcEffective::TcpOnly),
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
    fn auto_webrtc_follows_the_route() {
        let mut resolved = Resolved::default();
        assert_eq!(
            webrtc(WebRtcMode::Auto, &resolved),
            WebRtcEffective::TcpOnly
        );
        resolved.exit =
            serde_json::from_value(serde_json::json!({"ips": [], "country": "SE", "udp": true}))
                .ok();
        assert_eq!(
            webrtc(WebRtcMode::Auto, &resolved),
            WebRtcEffective::ProxyUdp
        );
        resolved.webrtc = Some(WebRtcEffective::TcpOnly);
        assert_eq!(
            webrtc(WebRtcMode::Auto, &resolved),
            WebRtcEffective::TcpOnly
        );
        assert_eq!(
            webrtc(WebRtcMode::Disabled, &resolved),
            WebRtcEffective::Disabled
        );
    }
}
