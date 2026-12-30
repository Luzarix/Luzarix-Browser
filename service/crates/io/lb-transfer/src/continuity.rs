//! Continuity check of a transferred profile: the digest written into the transfer file is compared with the one
//! taken at the recipient's first start, plus the network facts a site sees (the proxy and its exit country).
//! The result is "moved completely" (no differences) or the exact list of differences, each a message key with
//! its arguments (`docs/reference/transfer.md`, "Continuity differences").

use std::collections::{BTreeMap, BTreeSet};

use lb_control::digest::{ContinuityDigest, CookieShape, StorageShape};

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
    /// The proxy (`protocol://host:port`), `tor` for a way through Tor, or None for a direct connection.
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

/// One difference per signal group sites read otherwise.
fn surface_differences(before: &ContinuityDigest, after: &ContinuityDigest) -> Vec<Difference> {
    let (before, after) = (&before.surfaces, &after.surfaces);
    let groups: BTreeSet<&String> = before.keys().chain(after.keys()).collect();
    groups
        .into_iter()
        .filter(|group| before.get(*group) != after.get(*group))
        .map(|group| difference("surface", &[("group", group.clone())]))
        .collect()
}

/// The sender's cookies that are still valid at `now` (seconds since 1970) and gone. The first pages of the recipient
/// add their own and renew what is there, which is no difference.
fn cookies_missing(before: &ContinuityDigest, after: &ContinuityDigest, now: i64) -> usize {
    let place = |cookie: &CookieShape| {
        (
            cookie.domain.clone(),
            cookie.path.clone(),
            cookie.name.clone(),
            cookie.partition_key.clone(),
        )
    };
    let here: BTreeSet<_> = after.cookies.iter().map(place).collect();
    before
        .cookies
        .iter()
        .filter(|cookie| cookie.expires_minute.is_none_or(|expiry| expiry > now))
        .filter(|cookie| !here.contains(&place(cookie)))
        .count()
}

/// Origins of the sender that lost a kind of storage.
fn storage_missing(before: &ContinuityDigest, after: &ContinuityDigest) -> Vec<Difference> {
    let kept = |origin: &String, shape: &StorageShape| {
        after
            .storage
            .get(origin)
            .is_some_and(|now| shape.kinds.iter().all(|kind| now.kinds.contains(kind)))
    };
    before
        .storage
        .iter()
        .filter(|(origin, shape)| !kept(origin, shape))
        .map(|(origin, _)| difference("storage", &[("origin", origin.clone())]))
        .collect()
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
    found.extend(surface_differences(before, after));
    let missing = cookies_missing(before, after, now);
    if missing > 0 {
        let args = [
            ("before", before.cookies.len().to_string()),
            ("missing", missing.to_string()),
        ];
        found.push(difference("cookies", &args));
    }
    found.extend(storage_missing(before, after));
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
