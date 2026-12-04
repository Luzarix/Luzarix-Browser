//! `locale.matches_exit_country` (warning): a pinned first language belongs to the proxy's exit country (`de-DE` for DE); `auto` always fits.

use crate::context::{Context, describe, finding};
use crate::rules::Check;
use lb_profile_schema::auto_value::AutoOr;
use lb_profile_schema::validation::{Finding, Level, Rule};

/// The rule.
#[derive(Debug)]
pub struct This;

impl Check for This {
    fn rule(&self) -> Rule {
        describe(
            "locale.matches_exit_country",
            Level::Warning,
            &["locale.languages", "state.resolved.exit.country"],
        )
    }

    fn check(&self, context: &Context<'_>) -> Vec<Finding> {
        let Some(country) = context.exit_country() else {
            return Vec::new();
        };
        let AutoOr::Value(languages) = &context.profile.locale.languages else {
            return Vec::new();
        };
        let Some(first) = languages.0.first() else {
            return Vec::new();
        };
        let region = first.0.rsplit('-').next().unwrap_or_default();
        if first.0.contains('-') && !region.eq_ignore_ascii_case(country) {
            return vec![finding(
                &self.rule(),
                "locale.languages",
                &[
                    ("language", first.0.clone()),
                    ("country", country.to_string()),
                ],
            )];
        }
        Vec::new()
    }
}
