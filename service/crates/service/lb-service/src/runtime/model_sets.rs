//! The catalogue sets as the engine gets them in `contexts.open`: the GPU and voice sets as their catalogue records
//! (the voices with Chrome's network voices after the system's), the fonts as the set's whole family list with the
//! user's own fonts after it. A set the catalogue does not know goes as its reference, and the engine then leaves the
//! surface native.

use lb_catalog::Catalog;
use lb_catalog::records::gpu::GpuSetRecord;
use lb_control::model::CatalogDocument;
use lb_profile_schema::device::Device;
use lb_profile_schema::device::fonts::FontFamily;
use lb_profile_schema::device::keyboard::KeyboardLayout;
use lb_profile_schema::device::os::OsName;
use serde_json::{Value, json};

/// The network voices of desktop Google Chrome, in its order (two names have a non-breaking space, as Chrome's
/// `network_speech_synthesis/manifest.json` writes them).
const CHROME_NETWORK_VOICES: [(&str, &str); 19] = [
    ("Google Deutsch", "de-DE"),
    ("Google US English", "en-US"),
    ("Google UK English Female", "en-GB"),
    ("Google UK English Male", "en-GB"),
    ("Google español", "es-ES"),
    ("Google español de Estados Unidos", "es-US"),
    ("Google français", "fr-FR"),
    ("Google हिन्दी", "hi-IN"),
    ("Google Bahasa Indonesia", "id-ID"),
    ("Google italiano", "it-IT"),
    ("Google 日本語", "ja-JP"),
    ("Google 한국의", "ko-KR"),
    ("Google Nederlands", "nl-NL"),
    ("Google polski", "pl-PL"),
    ("Google português do Brasil", "pt-BR"),
    ("Google русский", "ru-RU"),
    ("Google\u{a0}普通话（中国大陆）", "zh-CN"),
    ("Google\u{a0}粤語（香港）", "zh-HK"),
    ("Google 國語（臺灣）", "zh-TW"),
];

/// The GPU set's catalogue record (its reference alone when the catalogue has no such set).
pub(super) fn gpu_document(catalog: &Catalog, device: &Device) -> CatalogDocument {
    let record = catalog.gpu(&device.gpu).map(document_of);
    record.unwrap_or_else(|| CatalogDocument(json!({"set": device.gpu})))
}

/// The record of a GPU set as the engine gets it.
pub(super) fn document_of(set: &GpuSetRecord) -> CatalogDocument {
    CatalogDocument(serde_json::to_value(set).unwrap_or_default())
}

/// The voice set's catalogue record with Chrome's network voices after the system's (its reference alone when the
/// catalogue has no such set).
pub(super) fn voice_document(catalog: &Catalog, device: &Device) -> CatalogDocument {
    let record = catalog.voices(&device.voices);
    CatalogDocument(
        record
            .and_then(|r| serde_json::to_value(r).ok())
            .map(with_network_voices)
            .unwrap_or_else(|| json!({"set": device.voices})),
    )
}

/// Adds the network voices every desktop Google Chrome lists after the system's (`localService` false; Chromium
/// builds without Google's speech extension, Chrome for Testing among them, lack them), unless the set has them.
fn with_network_voices(mut record: Value) -> Value {
    if let Some(voices) = record.get_mut("voices").and_then(Value::as_array_mut) {
        for (name, lang) in CHROME_NETWORK_VOICES {
            if !voices.iter().any(|voice| voice["name"] == *name) {
                voices.push(
                    json!({"name": name, "lang": lang, "local_service": false, "default": false}),
                );
            }
        }
    }
    record
}

/// The catalogue's record of a keyboard layout: what `getLayoutMap()` says and what the keys type.
pub(super) fn keyboard_document(
    catalog: &Catalog,
    os: OsName,
    keyboard: &KeyboardLayout,
) -> Option<CatalogDocument> {
    let record = catalog.keyboard(os, &keyboard.0)?;
    serde_json::to_value(record).ok().map(CatalogDocument)
}

/// Every font family of the device: the font set's, then the user's own ones, without repeats.
pub(super) fn font_families(catalog: &Catalog, device: &Device) -> Vec<FontFamily> {
    let set = catalog.font_families(&device.fonts).unwrap_or_default();
    let mut seen = std::collections::BTreeSet::new();
    set.into_iter()
        .map(FontFamily)
        .chain(device.user_fonts.iter().cloned())
        .filter(|family| seen.insert(family.0.clone()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use lb_profile_schema::Profile;

    fn example() -> Profile {
        serde_json::from_str(include_str!(
            "../../../../../../docs/reference/examples/profile-windows11-desktop.json"
        ))
        .expect("the example profile reads")
    }

    #[test]
    fn chrome_network_voices_follow_the_system_ones() {
        let record = json!({"voices": [
            {"name": "Microsoft David - English (United States)", "lang": "en-US", "local_service": true, "default": true},
            {"name": "Google US English", "lang": "en-US", "local_service": false, "default": false}]});
        let voices = with_network_voices(record)["voices"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        assert_eq!(voices.len(), 20);
        assert_eq!(voices[17]["name"], "Google\u{a0}普通话（中国大陆）");
        assert_eq!(voices[0]["default"], true);
        assert_eq!(
            voices
                .iter()
                .filter(|v| v["local_service"] == false)
                .count(),
            19
        );
    }

    #[test]
    fn a_keyboard_goes_with_what_its_keys_type() {
        let catalog = lb_catalog::builtin::catalog().expect("the built-in catalogue");
        let of =
            |name: &str| keyboard_document(catalog, OsName::Windows, &KeyboardLayout(name.into()));
        let german = of("de-AT");
        let german = german.expect("the German layout").0;
        assert_eq!(german["keys"]["KeyY"], "z");
        assert_eq!(german["typing"]["keys"]["KeyY"]["vk"], 90);
        assert!(of("xx-XX").is_none());
    }

    #[test]
    fn catalogue_sets_go_to_the_engine_expanded() {
        let catalog = lb_catalog::builtin::catalog().expect("the built-in catalogue");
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
        let gpu = gpu_document(catalog, &profile.device);
        assert!(
            gpu.0.as_object().is_some_and(|record| record.len() > 1),
            "{}",
            gpu.0
        );
        assert!(
            voice_document(catalog, &profile.device)
                .0
                .get("voices")
                .is_some()
        );
        let families = font_families(catalog, &profile.device);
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
