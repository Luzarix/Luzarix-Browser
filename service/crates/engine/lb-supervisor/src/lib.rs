//! Health of engine hosts: how a host ended, and whether to start it again ([`RestartPolicy`]).

#![forbid(unsafe_code)]

use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// How a host ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostExit {
    /// The service stopped it (or it exited with code 0 after `host.shutdown`).
    Clean,
    /// It ended on its own: a crash, a kill from outside, a lost channel.
    Crashed {
        /// Exit code, when the OS reported one.
        code: Option<i32>,
    },
}

impl HostExit {
    /// The exit of a process that ended with `status` while the service did not ask it to.
    pub fn of_status(
        status: std::io::Result<std::process::ExitStatus>,
        expected: bool,
    ) -> HostExit {
        match status {
            Ok(_) if expected => HostExit::Clean,
            Ok(status) => HostExit::Crashed {
                code: status.code(),
            },
            Err(_) => HostExit::Crashed { code: None },
        }
    }
}

/// Restarts allowed in a time window: a host that keeps crashing is left stopped.
#[derive(Debug, Clone)]
pub struct RestartPolicy {
    /// Restarts in the window.
    pub max_restarts: usize,
    /// The window.
    pub window: Duration,
    history: VecDeque<Instant>,
}

impl Default for RestartPolicy {
    fn default() -> Self {
        RestartPolicy::new(3, Duration::from_secs(300))
    }
}

impl RestartPolicy {
    /// At most `max_restarts` within `window`.
    pub fn new(max_restarts: usize, window: Duration) -> RestartPolicy {
        RestartPolicy {
            max_restarts,
            window,
            history: VecDeque::new(),
        }
    }

    /// Whether a crash at `now` may be followed by a restart; records the restart when it may.
    pub fn allow(&mut self, now: Instant) -> bool {
        while self
            .history
            .front()
            .is_some_and(|at| now.duration_since(*at) > self.window)
        {
            self.history.pop_front();
        }
        if self.history.len() >= self.max_restarts {
            return false;
        }
        self.history.push_back(now);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restarts_are_limited_within_the_window() {
        let mut policy = RestartPolicy::new(2, Duration::from_secs(60));
        let start = Instant::now();
        assert!(policy.allow(start));
        assert!(policy.allow(start + Duration::from_secs(1)));
        assert!(!policy.allow(start + Duration::from_secs(2)));
        assert!(policy.allow(start + Duration::from_secs(62)));
    }
}
