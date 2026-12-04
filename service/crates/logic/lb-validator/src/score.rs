//! The plausibility score: 100 without findings; each error costs 25, each warning 8, each info 1.

use lb_profile_schema::validation::{Finding, Level};

/// Points an error costs.
pub const ERROR_COST: u32 = 25;
/// Points a warning costs.
pub const WARNING_COST: u32 = 8;
/// Points an info costs.
pub const INFO_COST: u32 = 1;

/// The score of a list of findings.
pub fn score(findings: &[Finding]) -> u8 {
    let cost: u32 = findings
        .iter()
        .map(|f| match f.level {
            Level::Error => ERROR_COST,
            Level::Warning => WARNING_COST,
            Level::Info => INFO_COST,
        })
        .sum();
    100u32.saturating_sub(cost) as u8
}
