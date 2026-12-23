//! The counters a profile keeps about its runs: how often, how long, when last, and the newest engine it has seen.

use std::time::Duration;

use lb_profile_schema::{ProfileId, Timestamp};

use crate::service::Service;

fn now() -> Timestamp {
    Timestamp(
        time::OffsetDateTime::now_utc()
            .replace_nanosecond(0)
            .unwrap_or(time::OffsetDateTime::UNIX_EPOCH),
    )
}

/// A run began.
pub(super) fn started(service: &Service, id: &ProfileId) {
    if let Ok((_, mut state)) = service.profiles.get(id) {
        state.counters.starts += 1;
        state.counters.last_started_at = Some(now());
        if let Some(engine) = service.runtime.describe(id).0
            && state
                .highest_engine
                .as_ref()
                .is_none_or(|h| lb_engine_store::versions::older(h, &engine))
        {
            state.highest_engine = Some(engine);
        }
        let _ = service.profiles.write_state(&mut state);
    }
}

/// A run ended after `ran`.
pub(super) fn stopped(service: &Service, id: &ProfileId, ran: Duration) {
    if let Ok((_, mut state)) = service.profiles.get(id) {
        state.counters.run_seconds += ran.as_secs();
        state.counters.last_stopped_at = Some(now());
        let _ = service.profiles.write_state(&mut state);
    }
}
