//! Continuity check of a transferred profile: the digest written into the transfer file is compared with the one
//! taken at the recipient's first start, plus the network facts a site sees (the proxy and its exit country).
//! The result is "moved completely" (no differences) or the exact list of differences, each a message key with
//! its arguments (`docs/transfer.md`, "Continuity differences").

use std::collections::BTreeMap;

use lb_control::digest::ContinuityDigest;

/// One difference: a message key and its arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Difference {
    /// Key in the message catalogues (`transfer.difference.exit_country`).
    pub key: String,
    /// Values for the message's placeholders.
    pub args: BTreeMap<String, String>,
}

/// What a site sees of the network.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NetworkFacts {
    /// The proxy (`protocol://host:port`), or None for a direct connection.
    pub proxy: Option<String>,
    /// The exit country (ISO 3166-1 alpha-2), when known.
    pub exit_country: Option<String>,
}

fn difference(key: &str, args: &[(&str, String)]) -> Difference {
    Difference {
        key: format!("transfer.difference.{key}"),
        args: args
            .iter()
            .map(|(k, v)| ((*k).to_string(), v.clone()))
            .collect(),
    }
}

fn counted(before: usize, after: usize, changed: usize) -> Vec<(&'static str, String)> {
    vec![
        ("before", before.to_string()),
        ("after", after.to_string()),
        ("changed", changed.to_string()),
    ]
}

/// One difference per key whose value differs between two maps.
fn map_differences<V: PartialEq>(
    key: &str,
    argument: &str,
    before: &BTreeMap<String, V>,
    after: &BTreeMap<String, V>,
) -> Vec<Difference> {
    let names: std::collections::BTreeSet<&String> = before.keys().chain(after.keys()).collect();
    names
        .into_iter()
        .filter(|name| before.get(*name) != after.get(*name))
        .map(|name| difference(key, &[(argument, name.clone())]))
        .collect()
}

fn cookie_difference(before: &ContinuityDigest, after: &ContinuityDigest) -> Option<Difference> {
    let missing = before
        .cookies
        .iter()
        .filter(|c| !after.cookies.contains(c))
        .count();
    let added = after
        .cookies
        .iter()
        .filter(|c| !before.cookies.contains(c))
        .count();
    let changed = missing + added;
    (changed > 0).then(|| {
        difference(
            "cookies",
            &counted(before.cookies.len(), after.cookies.len(), changed),
        )
    })
}

/// Whether a remembered connection of the sender that is still valid at `now` (seconds since 1970) is missing. New
/// ones are no difference: the first pages of the recipient add their own.
fn connections_missing(before: &ContinuityDigest, after: &ContinuityDigest, now: i64) -> bool {
    before
        .connections
        .iter()
        .filter(|known| known.expires_minute > now)
        .any(|known| {
            !after
                .connections
                .iter()
                .any(|c| (c.kind, &c.id) == (known.kind, &known.id))
        })
}

/// Differences between the sender's digest and the recipient's, taken at `now` (seconds since 1970).
pub fn compare(before: &ContinuityDigest, after: &ContinuityDigest, now: i64) -> Vec<Difference> {
    let mut found = Vec::new();
    if after.engine.parts().unwrap_or_default() < before.engine.parts().unwrap_or_default() {
        let args = [
            ("before", before.engine.0.clone()),
            ("after", after.engine.0.clone()),
        ];
        found.push(difference("engine_older", &args));
    }
    found.extend(map_differences(
        "surface",
        "group",
        &before.surfaces,
        &after.surfaces,
    ));
    found.extend(cookie_difference(before, after));
    found.extend(map_differences(
        "storage",
        "origin",
        &before.storage,
        &after.storage,
    ));
    if before.site_settings != after.site_settings || connections_missing(before, after, now) {
        found.push(difference("site_settings", &[]));
    }
    if before.catalog != after.catalog {
        found.push(difference("catalog", &[]));
    }
    found
}

/// Differences of the network a site sees.
pub fn compare_network(before: &NetworkFacts, after: &NetworkFacts) -> Vec<Difference> {
    let label = |value: &Option<String>| value.clone().unwrap_or_else(|| "none".into());
    let mut found = Vec::new();
    if before.proxy != after.proxy {
        found.push(difference(
            "proxy",
            &[
                ("before", label(&before.proxy)),
                ("after", label(&after.proxy)),
            ],
        ));
    }
    if let (Some(was), Some(now)) = (&before.exit_country, &after.exit_country)
        && was != now
    {
        found.push(difference(
            "exit_country",
            &[("before", was.clone()), ("after", now.clone())],
        ));
    }
    found
}
