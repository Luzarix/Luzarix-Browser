//! The consistency validator (plan §5.4, §5.6): rules read a profile, its state and the catalogue and report
//! findings at three levels (`error` — the profile starts only after the user confirms; `warning`; `info`); the
//! report carries a plausibility score 0–100. Message texts live in `messages/{en,ru}.json` under the rules'
//! message keys (`validator.<rule id>`), for the manager's i18n.
//!
//! - [`rules`]: one file per rule in `rules/<area>/`, all listed in [`rules::all`];
//! - [`score`], [`report`]: the result.

#![forbid(unsafe_code)]

pub mod context;
pub mod report;
pub mod rules;
pub mod score;

pub use context::Context;
pub use report::validate;
