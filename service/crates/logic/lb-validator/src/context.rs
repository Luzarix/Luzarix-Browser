//! What rules read, and the helpers they share.

use std::collections::BTreeMap;

use lb_catalog::Catalog;
use lb_platform::host::HostFacts;
use lb_profile_schema::device::look::Twins;
use lb_profile_schema::device::os::OsName;
use lb_profile_schema::validation::{FieldPath, Finding, MessageKey, Rule};
use lb_profile_schema::{Profile, ProfileState};

/// Input of the rules.
#[derive(Debug, Clone, Copy)]
pub struct Context<'a> {
    /// The profile.
    pub profile: &'a Profile,
    /// Its state (resolved exit, when known).
    pub state: Option<&'a ProfileState>,
    /// The catalogue its sets come from.
    pub catalog: &'a Catalog,
    /// The OS of the computer that runs the profile.
    pub host_os: Option<OsName>,
    /// Facts of that computer, when the check runs on it.
    pub host: Option<&'a HostFacts>,
    /// The other profiles a site can take for the same computer.
    pub twins: Twins,
}

impl Context<'_> {
    /// The exit country of the profile's proxy, when resolved.
    pub fn exit_country(&self) -> Option<&str> {
        self.state?
            .resolved
            .exit
            .as_ref()
            .map(|exit| exit.country.0.as_str())
    }
}

/// A finding of `rule` about `field`.
pub fn finding(rule: &Rule, field: &str, args: &[(&str, String)]) -> Finding {
    Finding {
        rule: rule.id.clone(),
        level: rule.level,
        message_key: rule.message_key.clone(),
        field: FieldPath(field.to_string()),
        args: args
            .iter()
            .map(|(k, v)| ((*k).to_string(), v.clone()))
            .collect::<BTreeMap<_, _>>(),
    }
}

/// The description of a rule; its message key is `validator.<id>`.
pub fn describe(id: &str, level: lb_profile_schema::validation::Level, fields: &[&str]) -> Rule {
    Rule {
        id: lb_profile_schema::validation::RuleId(id.to_string()),
        level,
        message_key: MessageKey(format!("validator.{id}")),
        fields: fields.iter().map(|f| FieldPath((*f).to_string())).collect(),
    }
}

/// `windows` / `macos`.
pub fn os_name(os: OsName) -> &'static str {
    match os {
        OsName::Windows => "windows",
        OsName::Macos => "macos",
    }
}
