//! Params of the profile actions that are more than a selector: new profiles from the window's draft, and a folder
//! change (the meta section is replaced whole, so it is read first and written back at the same revision).

use std::collections::BTreeMap;

use lb_api::common::selectors::{ProfileSelector, ProfileTarget};
use lb_api::methods::fingerprint::generate::FingerprintRequest;
use lb_api::methods::profiles::create::{DeviceSource, ProfileCreateParams};
use lb_api::methods::profiles::get::ProfilesGet;
use lb_api::methods::profiles::meta::ProfileMeta;
use lb_api::methods::profiles::update::{ProfileUpdateParams, ProfilesUpdate};
use lb_api::methods::proxies::info::ProxyUrl;
use lb_profile_schema::automation::Automation;
use lb_profile_schema::behavior::Behavior;
use lb_profile_schema::locale::Locale;
use lb_profile_schema::network::Network;
use lb_profile_schema::profile::{FolderName, ProfileColor, ProfileName, Tag};
use lb_profile_schema::start::Start;
use lb_profile_schema::validation::FieldPath;
use lb_profile_schema::{Device, Profile};
use serde::Deserialize;

use crate::error::AppResult;
use crate::service::ServiceLink;

/// New profiles as the window describes them; everything not named takes the service's safe defaults. Each profile
/// gets its own seed from the service.
#[derive(Debug, Clone, Deserialize)]
pub struct Draft {
    /// One profile per name.
    pub names: Vec<String>,
    /// Folder; absent means the root.
    #[serde(default)]
    pub folder: Option<String>,
    /// Tags of every profile.
    #[serde(default)]
    pub tags: Vec<String>,
    /// What each generated model must fit (OS, country, kind of computer, this computer's real values).
    #[serde(default)]
    pub fingerprint: FingerprintRequest,
    /// A model the user has looked at (`fingerprint.generate`): used as it is instead of a generated one.
    #[serde(default)]
    pub device: Option<Box<Device>>,
    /// Fields of that model the user fixed: they stay when it is regenerated (ADR 0009).
    #[serde(default)]
    pub locks: Vec<FieldPath>,
    /// Proxy URLs, given to the profiles in turn (the first to the first profile, and so on, round again).
    #[serde(default)]
    pub proxies: Vec<String>,
    /// Colour mark of every profile.
    #[serde(default)]
    pub color: Option<ProfileColor>,
    /// Notes of every profile.
    #[serde(default)]
    pub notes: String,
    /// What the user set by hand before the profiles exist, for every one of them.
    #[serde(flatten)]
    pub settings: DraftSettings,
}

/// The sections of new profiles beside their model; what is not named is as the service makes it.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct DraftSettings {
    /// Languages, time zone, place.
    #[serde(default)]
    pub locale: Locale,
    /// A proxy of the list, WebRTC, QUIC.
    #[serde(default)]
    pub network: Network,
    /// How the input of programs reaches the pages.
    #[serde(default)]
    pub behavior: Behavior,
    /// The window, the session, the pages opened first.
    #[serde(default)]
    pub start: Start,
    /// The DevTools endpoint.
    #[serde(default)]
    pub automation: Automation,
}

/// `profiles.create` params of profile `index` of the draft.
pub fn create_params(index: usize, name: String, draft: &Draft) -> ProfileCreateParams {
    let device = match &draft.device {
        Some(model) => DeviceSource::Model(model.clone()),
        None => DeviceSource::Generate(draft.fingerprint.clone()),
    };
    let proxy_url = (!draft.proxies.is_empty())
        .then(|| ProxyUrl(draft.proxies[index % draft.proxies.len()].clone()));
    ProfileCreateParams {
        meta: ProfileMeta {
            name: ProfileName(name),
            folder: draft.folder.clone().map(FolderName),
            tags: draft.tags.iter().cloned().map(Tag).collect(),
            labels: BTreeMap::new(),
            color: draft.color,
            notes: draft.notes.clone(),
        },
        device,
        locale: draft.settings.locale.clone(),
        network: draft.settings.network.clone(),
        proxy_url,
        behavior: draft.settings.behavior.clone(),
        start: draft.settings.start.clone(),
        automation: draft.settings.automation.clone(),
        locks: draft.locks.clone(),
    }
}

/// Moves one profile to `folder`.
pub async fn move_to(
    link: &ServiceLink,
    id: String,
    folder: Option<String>,
    force: bool,
) -> AppResult<()> {
    let target = ProfileTarget {
        profile: ProfileSelector(id.clone()),
    };
    let info = link.call::<ProfilesGet>(&target).await?;
    let mut meta = meta_of(&info.profile);
    meta.folder = folder.map(FolderName);
    let params = ProfileUpdateParams {
        profile: ProfileSelector(id),
        force,
        if_revision: Some(info.profile.revision),
        meta: Some(meta),
        device: None,
        locale: None,
        network: None,
        noise: None,
        behavior: None,
        start: None,
        automation: None,
        diagnostics: None,
        locks: None,
    };
    link.call::<ProfilesUpdate>(&params).await.map(drop)
}

fn meta_of(profile: &Profile) -> ProfileMeta {
    ProfileMeta {
        name: profile.name.clone(),
        folder: profile.folder.clone(),
        tags: profile.tags.clone(),
        labels: profile.labels.clone(),
        color: profile.color,
        notes: profile.notes.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_draft_reads_as_the_window_sends_it() {
        let draft: Draft = serde_json::from_str(
            r#"{"names":["Shop 1","Shop 2","Shop 3"],"folder":"Shops","tags":["eu"],
                "fingerprint":{"os":"windows","country":"DE","like_host":false},
                "proxies":["socks5://10.0.0.1:1080","http://u:p@10.0.0.2:8080"]}"#,
        )
        .expect("draft");
        let third = serde_json::to_value(create_params(2, "Shop 3".into(), &draft)).expect("json");
        assert_eq!(third["meta"]["folder"], "Shops");
        assert_eq!(third["meta"]["tags"][0], "eu");
        assert_eq!(third["device"]["generate"]["os"], "windows");
        assert_eq!(third["device"]["generate"]["country"], "DE");
        assert_eq!(third["proxy_url"], "socks5://10.0.0.1:1080");
        assert_eq!(third["locale"]["timezone"], "auto");
    }

    #[test]
    fn what_was_set_by_hand_reaches_the_profile() {
        let draft: Draft = serde_json::from_str(
            r#"{"names":["Shop"],"color":"teal","notes":"for tests",
                "locale":{"languages":["de-DE"],"timezone":"Europe/Berlin","geolocation":"auto"},
                "network":{"webrtc":"disabled","quic":"auto"},
                "start":{"window_mode":"visible","restore_session":false,"urls":["https://example.com/"]},
                "behavior":{"input":"direct"},"automation":{"cdp":true}}"#,
        )
        .expect("draft");
        let made = serde_json::to_value(create_params(0, "Shop".into(), &draft)).expect("json");
        assert_eq!(made["meta"]["color"], "teal");
        assert_eq!(made["meta"]["notes"], "for tests");
        assert_eq!(made["locale"]["timezone"], "Europe/Berlin");
        assert_eq!(made["network"]["webrtc"], "disabled");
        assert_eq!(made["start"]["urls"][0], "https://example.com/");
        assert_eq!(made["behavior"]["input"], "direct");
        assert_eq!(made["automation"]["cdp"], true);
    }
}
