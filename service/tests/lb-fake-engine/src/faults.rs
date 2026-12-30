//! Failures on request, from `LB_FAKE_ENGINE_FAULT`: `slow-start:<ms>`, `crash-after:<ms>`,
//! `disconnect-after:<ms>`, `exit-early`, `late-digest` (several separated by commas).

use std::time::Duration;

/// Environment variable with the faults.
pub const FAULT_VARIABLE: &str = "LB_FAKE_ENGINE_FAULT";

/// Failures to inject.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Faults {
    /// Wait before `host.hello`.
    pub slow_start: Option<Duration>,
    /// Exit the process (code 3) after this time.
    pub crash_after: Option<Duration>,
    /// Exit the process (code 4) instead of connecting.
    pub exit_early: bool,
    /// Close the channel after this time.
    pub disconnect_after: Option<Duration>,
    /// Give no continuity digest before the databases were compacted, which a stop asks for first.
    pub late_digest: bool,
}

impl Faults {
    /// Parses a fault list; unknown entries are ignored.
    pub fn parse(text: &str) -> Faults {
        let mut faults = Faults::default();
        for entry in text.split(',').map(str::trim) {
            faults.late_digest |= entry == "late-digest";
            faults.exit_early |= entry == "exit-early";
            let Some((name, value)) = entry.split_once(':') else {
                continue;
            };
            let Ok(ms) = value.parse::<u64>() else {
                continue;
            };
            let duration = Some(Duration::from_millis(ms));
            match name {
                "slow-start" => faults.slow_start = duration,
                "crash-after" => faults.crash_after = duration,
                "disconnect-after" => faults.disconnect_after = duration,
                _ => {}
            }
        }
        faults
    }

    /// The faults of the environment.
    pub fn from_environment() -> Faults {
        std::env::var(FAULT_VARIABLE)
            .map(|text| Faults::parse(&text))
            .unwrap_or_default()
    }
}
