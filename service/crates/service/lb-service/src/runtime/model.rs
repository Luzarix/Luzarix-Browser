//! What `contexts.open` carries: the resolved model, the route, the data key, folders and settings.
//!
//! The catalogue sets go to the engine expanded: the GPU and voice sets as their catalogue records, the fonts as the
//! set's whole family list with the user's own fonts after it (a set the catalogue does not know goes as its reference,
//! and the engine then leaves the surface native). `auto` locale values fall back to `en-US` / `UTC`. The route is
//! the run's gateway listener and token.

use lb_control::contexts::ContextOpenParams;
use lb_control::model::{CatalogDocument, EngineModel};
use lb_control::route::{ContextPaths, ContextSettings, DataKey, NetworkRoute};
use lb_profile_schema::device::Device;
use lb_profile_schema::device::fonts::FontFamily;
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
    network: NetworkRoute,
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
        gpu: gpu_document(device),
        fonts: font_families(device),
        voices: voice_document(device),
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

/// The GPU set's catalogue record (its reference alone when the catalogue has no such set).
fn gpu_document(device: &Device) -> CatalogDocument {
    let record = crate::fingerprint::catalog()
        .ok()
        .and_then(|catalog| catalog.gpu(&device.gpu));
    CatalogDocument(
        record
            .and_then(|r| serde_json::to_value(r).ok())
            .unwrap_or_else(|| json!({"set": device.gpu})),
    )
}

/// The voice set's catalogue record (its reference alone when the catalogue has no such set).
fn voice_document(device: &Device) -> CatalogDocument {
    let record = crate::fingerprint::catalog()
        .ok()
        .and_then(|catalog| catalog.voices(&device.voices));
    CatalogDocument(
        record
            .and_then(|r| serde_json::to_value(r).ok())
            .unwrap_or_else(|| json!({"set": device.voices})),
    )
}

/// Every font family of the device: the font set's, then the user's own ones, without repeats.
fn font_families(device: &Device) -> Vec<FontFamily> {
    let set = crate::fingerprint::catalog()
        .ok()
        .and_then(|catalog| catalog.font_families(&device.fonts))
        .unwrap_or_default();
    let mut seen = std::collections::BTreeSet::new();
    set.into_iter()
        .map(FontFamily)
        .chain(device.user_fonts.iter().cloned())
        .filter(|family| seen.insert(family.0.clone()))
        .collect()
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

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Profile {
        serde_json::from_str(include_str!(
            "../../../../../../docs/examples/profile-windows11-desktop.json"
        ))
        .expect("the example profile reads")
    }

    #[test]
    fn catalogue_sets_go_to_the_engine_expanded() {
        let catalog = crate::fingerprint::catalog().expect("the built-in catalogue");
        let gpu = catalog.gpu_sets.first().expect("a GPU set");
        let mut profile = example();
        profile.device.gpu = lb_profile_schema::catalog_ref::CatalogRef {
            set: gpu.id.clone(),
            version: gpu.version,
        };
        let fonts = catalog
            .font_sets
            .iter()
            .find(|set| !set.families.is_empty())
            .expect("a font set");
        profile.device.fonts = lb_profile_schema::catalog_ref::CatalogRef {
            set: fonts.id.clone(),
            version: fonts.version,
        };
        let known = fonts.families[0].clone();
        profile.device.user_fonts = vec![FontFamily("My Font".into()), FontFamily(known.clone())];
        let gpu = gpu_document(&profile.device);
        assert!(
            gpu.0.as_object().is_some_and(|record| record.len() > 1),
            "{}",
            gpu.0
        );
        assert!(voice_document(&profile.device).0.get("voices").is_some());
        let families = font_families(&profile.device);
        assert_eq!(
            families.last().map(|family| family.0.as_str()),
            Some("My Font")
        );
        assert_eq!(
            families.iter().filter(|family| family.0 == known).count(),
            1
        );
    }
}
