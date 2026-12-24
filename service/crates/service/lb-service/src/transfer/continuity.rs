//! Continuity of transferred profiles: the digest saved when a profile stops (`digest.json`, sent in the transfer
//! file), the expected digest an import leaves (`expected-digest.json`), and the comparison at the recipient's first
//! start — `profile.warning` per difference, the result in `continuity.json`.

use std::path::Path;

use lb_api::events::profile::{ProfileWarning, WarningSource};
use lb_api::methods::profiles::info::{ContinuityDifference, ContinuityReport};
use lb_control::contexts::{ContextTarget, ContextsDigest};
use lb_control::digest::ContinuityDigest;
use lb_engine_link::EngineLink;
use lb_profile_schema::validation::MessageKey;
use lb_profile_schema::{Profile, ProfileId, ProfileState};
use lb_transfer::continuity::{Difference, NetworkFacts, compare, compare_network};
use serde::{Deserialize, Serialize};

use crate::service::Service;

/// What the sender's side looked like, left by an import for the first start.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Expected {
    /// The sender's digest, when the file carried one.
    pub digest: Option<ContinuityDigest>,
    /// The sender's proxy (`protocol://host:port`).
    pub proxy: Option<String>,
    /// The sender's exit country.
    pub exit_country: Option<String>,
}

/// The result of the first-start comparison.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Outcome {
    complete: bool,
    differences: Vec<(String, std::collections::BTreeMap<String, String>)>,
}

const DIGEST: &str = "digest.json";
const EXPECTED: &str = "expected-digest.json";
const OUTCOME: &str = "continuity.json";

fn write_json(path: &Path, value: &impl Serialize) {
    let _ = std::fs::write(path, serde_json::to_vec_pretty(value).unwrap_or_default());
}

fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Option<T> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

/// Takes and saves the digest of a running profile (before it stops).
pub async fn save_digest(service: &Service, id: &ProfileId, link: &EngineLink) {
    let target = ContextTarget { profile: *id };
    let call = link.call::<ContextsDigest>(&target);
    // A stop never waits long for it: the engine answers within 15 s or says which part did not.
    if let Ok(Ok(digest)) = tokio::time::timeout(DIGEST_WAIT, call).await {
        write_json(&service.layout.profile(id).join(DIGEST), &digest);
    }
}

/// How long a stop waits for the continuity digest.
const DIGEST_WAIT: std::time::Duration = std::time::Duration::from_secs(20);

/// The digest saved at the last stop.
pub fn saved_digest(service: &Service, id: &ProfileId) -> Option<ContinuityDigest> {
    read_json(&service.layout.profile(id).join(DIGEST))
}

/// Leaves the expectation in a staged profile folder (it moves in with the folder).
pub fn expect(folder: &Path, expected: &Expected) {
    write_json(&folder.join(EXPECTED), expected);
}

fn now_seconds() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs() as i64)
}

/// The network a site sees for a profile.
pub fn network_facts(service: &Service, profile: &Profile, state: &ProfileState) -> NetworkFacts {
    let proxy = profile.network.proxy.as_ref().and_then(|id| {
        let records = service.proxies.all().ok()?;
        let record = records.into_iter().find(|r| r.id == id.0)?;
        Some(format!(
            "{}://{}:{}",
            record.protocol, record.host, record.port
        ))
    });
    let exit_country = state
        .resolved
        .exit
        .as_ref()
        .map(|exit| exit.country.0.clone());
    NetworkFacts {
        proxy,
        exit_country,
    }
}

fn warn(service: &Service, id: &ProfileId, difference: &Difference) {
    service.events.publish(&ProfileWarning {
        id: *id,
        source: WarningSource::Engine,
        message_key: MessageKey(difference.key.clone()),
        args: difference.args.clone(),
    });
}

/// At the first start after an import: compares and reports, then forgets the expectation.
pub async fn check_first_start(service: &Service, id: &ProfileId, link: &EngineLink) {
    let folder = service.layout.profile(id);
    let Some(expected) = read_json::<Expected>(&folder.join(EXPECTED)) else {
        return;
    };
    let mut differences = Vec::new();
    if let Some(before) = &expected.digest
        && let Ok(after) = link
            .call::<ContextsDigest>(&ContextTarget { profile: *id })
            .await
    {
        differences.extend(compare(before, &after, now_seconds()));
    }
    if let Ok((profile, state)) = service.profiles.get(id) {
        let before = NetworkFacts {
            proxy: expected.proxy.clone(),
            exit_country: expected.exit_country.clone(),
        };
        differences.extend(compare_network(
            &before,
            &network_facts(service, &profile, &state),
        ));
    }
    for difference in &differences {
        warn(service, id, difference);
    }
    tracing::info!(profile = %id.0, differences = differences.len(), "continuity of a transferred profile checked");
    let outcome = Outcome {
        complete: differences.is_empty(),
        differences: differences.into_iter().map(|d| (d.key, d.args)).collect(),
    };
    write_json(&folder.join(OUTCOME), &outcome);
    let _ = std::fs::remove_file(folder.join(EXPECTED));
}

/// The result of the first-start comparison, once there was one.
pub fn report(service: &Service, id: &ProfileId) -> Option<ContinuityReport> {
    let outcome: Outcome = read_json(&service.layout.profile(id).join(OUTCOME))?;
    let differences = outcome.differences.into_iter();
    Some(ContinuityReport {
        differences: differences
            .map(|(key, args)| ContinuityDifference {
                message_key: MessageKey(key),
                args,
            })
            .collect(),
    })
}

/// Whether the profile still waits for its first-start comparison.
pub fn pending(service: &Service, id: &ProfileId) -> bool {
    service.layout.profile(id).join(EXPECTED).exists()
}
