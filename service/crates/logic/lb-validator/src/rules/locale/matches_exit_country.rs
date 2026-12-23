//! `locale.matches_exit_country` (warning): a pinned first language belongs to the proxy's exit country: it names its
//! region (`de-DE` for DE), names none, or is what Chrome speaks there (`es-419` in Mexico); `auto` always fits.

use crate::context::{Context, describe, finding};
use crate::rules::Check;
use lb_profile_schema::auto_value::AutoOr;
use lb_profile_schema::locale::CountryCode;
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
        let usual = lb_locale::languages_in(&CountryCode(country.to_string()));
        let fits = region.eq_ignore_ascii_case(country) || usual.0.first() == Some(first);
        if first.0.contains('-') && !fits {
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
