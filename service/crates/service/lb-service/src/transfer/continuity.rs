//! Continuity of transferred profiles: the digest saved when a profile stops (`digest.json`, sent in the transfer
//! file), the expected digest an import leaves (`expected-digest.json`), and the comparison in the recipient's first
//! run — `profile.warning` per difference, the result in `continuity.json`.

use std::path::Path;

use lb_api::events::profile::{ProfileWarning, WarningSource};
use lb_api::methods::profiles::info::{ContinuityDifference, ContinuityReport};
use lb_control::contexts::{ContextTarget, ContextsDigest};
use lb_control::digest::ContinuityDigest;
use lb_engine_link::EngineLink;
use lb_profile_schema::network::{ProxyId, Route};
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

/// How long a digest is waited for: the engine answers within 15 s or says which part did not.
const DIGEST_WAIT: std::time::Duration = std::time::Duration::from_secs(20);

/// The digest of a running profile, unless the engine cannot give it.
async fn take_digest(id: &ProfileId, link: &EngineLink) -> Option<ContinuityDigest> {
    let target = ContextTarget { profile: *id };
    let call = link.call::<ContextsDigest>(&target);
    tokio::time::timeout(DIGEST_WAIT, call).await.ok()?.ok()
}

/// Takes and saves the digest of a running profile (before it stops). A first run that ended before the comparison at
/// its start is compared now.
pub async fn save_digest(service: &Service, id: &ProfileId, link: &EngineLink) {
    if let Some(digest) = take_digest(id, link).await {
        write_json(&service.layout.profile(id).join(DIGEST), &digest);
        settle(service, id, Some(&digest));
    }
}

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

/// `protocol://host:port` of a listed proxy.
fn address_of(service: &Service, proxy: &ProxyId) -> Option<String> {
    let records = service.proxies.all().ok()?;
    let record = records.into_iter().find(|r| r.id == proxy.0)?;
    let (protocol, host, port) = (&record.protocol, &record.host, record.port);
    Some(format!("{protocol}://{host}:{port}"))
}

/// The network a site sees for a profile.
pub fn network_facts(service: &Service, profile: &Profile, state: &ProfileState) -> NetworkFacts {
    let proxy = match &profile.network.route {
        Route::Direct => None,
        Route::Proxy(proxy) => address_of(service, proxy),
        Route::Tor(_) => Some("tor".into()),
    };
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

/// At the first start after an import: compares with what the profile has now.
pub async fn check_first_start(service: &Service, id: &ProfileId, link: &EngineLink) {
    let digest = take_digest(id, link).await;
    settle(service, id, digest.as_ref());
}

/// Compares with the expectation of an import, reports, and forgets it. Without the digest that it asks for nothing is
/// known, so it stays for the next one.
fn settle(service: &Service, id: &ProfileId, now: Option<&ContinuityDigest>) {
    let folder = service.layout.profile(id);
    let Some(expected) = read_json::<Expected>(&folder.join(EXPECTED)) else {
        return;
    };
    let mut differences = match (&expected.digest, now) {
        (Some(before), Some(now)) => compare(before, now, now_seconds()),
        (Some(_), None) => return,
        (None, _) => Vec::new(),
    };
    // The digests of the start and of the stop may come at once: one of them is enough.
    if std::fs::remove_file(folder.join(EXPECTED)).is_err() {
        return;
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
}

/// The result of the comparison, once there was one.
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

/// Whether the profile still waits for its comparison.
pub fn pending(service: &Service, id: &ProfileId) -> bool {
    service.layout.profile(id).join(EXPECTED).exists()
}
