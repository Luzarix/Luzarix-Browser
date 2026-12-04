//! Running every rule: findings ordered errors first, then by rule, with the score.

use lb_profile_schema::validation::ValidationReport;

use crate::context::Context;
use crate::rules::all;
use crate::score::score;

/// Validates the profile of `context`.
pub fn validate(context: &Context<'_>) -> ValidationReport {
    let mut findings: Vec<_> = all().iter().flat_map(|rule| rule.check(context)).collect();
    findings
        .sort_by(|a, b| (a.level, &a.rule.0, &a.field.0).cmp(&(b.level, &b.rule.0, &b.field.0)));
    ValidationReport {
        score: score(&findings),
        findings,
    }
}
