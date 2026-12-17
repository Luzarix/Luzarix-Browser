//! Format of validator rules and of their findings.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A consistency rule of the validator, described as data; the check itself is code of the validator.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    /// Stable identifier.
    pub id: RuleId,
    /// Level of a finding of this rule.
    pub level: Level,
    /// Key of the explanation in the message catalogues (English and Russian at least).
    pub message_key: MessageKey,
    /// Fields of the profile the rule reads.
    #[schemars(length(min = 1))]
    pub fields: Vec<FieldPath>,
}

/// Result of validating a profile.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ValidationReport {
    /// Plausibility score: 100 for a profile without findings.
    #[schemars(range(max = 100))]
    pub score: u8,
    /// Findings, errors first.
    #[serde(default)]
    pub findings: Vec<Finding>,
}

/// One finding of a rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Finding {
    /// The rule that found it.
    pub rule: RuleId,
    /// Its level.
    pub level: Level,
    /// Key of the message in the message catalogues.
    pub message_key: MessageKey,
    /// The field the finding is about.
    pub field: FieldPath,
    /// Values for the placeholders of the message.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub args: BTreeMap<String, String>,
}

/// Level of a finding.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    /// The profile starts only after the user confirms.
    Error,
    /// Shown to the user; lowers the score.
    Warning,
    /// Shown to the user.
    Info,
}

/// Identifier of a rule: dotted lowercase words (`gpu.angle_backend_matches_os`).
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct RuleId(
    #[schemars(regex(pattern = r"^[a-z][a-z0-9_]*(\.[a-z][a-z0-9_]*)+$"))] pub String,
);

/// Key of a message in the message catalogues (`validator.gpu.angle_backend_matches_os`).
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct MessageKey(#[schemars(regex(pattern = r"^[a-z][a-z0-9_]*(\.[a-z0-9_]+)+$"))] pub String);

/// Path of a field in the profile: dotted names with list indices (`device.screens[0].dpr`).
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct FieldPath(
    #[schemars(regex(pattern = r"^[a-z_]+(\[[0-9]+\])?(\.[a-z_]+(\[[0-9]+\])?)*$"))] pub String,
);

impl FieldPath {
    /// Whether the path has the form of the schema's pattern: names of `a-z` and `_`, each with an optional list
    /// index, joined by dots.
    pub fn is_well_formed(&self) -> bool {
        !self.0.is_empty() && self.0.split('.').all(segment_is_well_formed)
    }
}

fn segment_is_well_formed(segment: &str) -> bool {
    let (name, index) = match segment.split_once('[') {
        Some((name, rest)) => match rest.strip_suffix(']') {
            Some(digits) => (name, Some(digits)),
            None => return false,
        },
        None => (segment, None),
    };
    !name.is_empty()
        && name.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
        && index.is_none_or(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
}

#[cfg(test)]
mod field_path_tests {
    use super::FieldPath;

    #[test]
    fn paths_of_the_schema_pattern_are_well_formed_and_others_are_not() {
        for good in [
            "device.cpu.cores",
            "device.screens[0]",
            "device.screens[12].dpr",
            "locale.timezone",
        ] {
            assert!(FieldPath(good.into()).is_well_formed(), "{good}");
        }
        for bad in [
            "",
            "Device",
            "device..cpu",
            "device.screens[]",
            "device.screens[a]",
            "device.cpu cores",
            "a[1",
        ] {
            assert!(!FieldPath(bad.into()).is_well_formed(), "{bad}");
        }
    }
}
