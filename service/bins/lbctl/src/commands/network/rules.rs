//! `lbctl network rules` → `network.rules.set`.

use clap::Args;
use serde_json::{Value, json};

/// Set the request rules of a profile (none given: remove them all). The first rule an address matches counts;
/// blocks come before headers.
#[derive(Debug, Args)]
pub(crate) struct RulesArgs {
    /// Profile id or name.
    pub(crate) profile: String,
    /// Block the addresses matching this pattern (`*` is any text).
    #[arg(long, value_name = "PATTERN")]
    pub(crate) block: Vec<String>,
    /// Set a request header for the addresses matching a pattern; an empty value removes it.
    #[arg(long, num_args = 2, value_names = ["PATTERN", "NAME=VALUE"])]
    pub(crate) header: Vec<String>,
}

impl RulesArgs {
    /// The API request.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        let mut rules: Vec<Value> = self
            .block
            .iter()
            .map(|pattern| json!({"url_pattern": pattern, "action": "block"}))
            .collect();
        for (pattern, headers) in headers_by_pattern(&self.header) {
            rules.push(json!({"url_pattern": pattern, "action": {"set_headers": headers}}));
        }
        (
            "network.rules.set",
            json!({"profile": self.profile, "rules": rules}),
        )
    }
}

/// The headers of each pattern in the order the patterns were given first: only one rule counts for an address, so the
/// headers of a pattern belong into one.
fn headers_by_pattern(given: &[String]) -> Vec<(&str, serde_json::Map<String, Value>)> {
    let mut patterns: Vec<(&str, serde_json::Map<String, Value>)> = Vec::new();
    for [pattern, header] in given.as_chunks::<2>().0 {
        let (name, value) = header.split_once('=').unwrap_or((header, ""));
        let at = patterns
            .iter()
            .position(|(known, _)| *known == pattern.as_str());
        let at = at.unwrap_or_else(|| {
            patterns.push((pattern.as_str(), serde_json::Map::new()));
            patterns.len() - 1
        });
        patterns[at].1.insert(name.into(), value.into());
    }
    patterns
}
