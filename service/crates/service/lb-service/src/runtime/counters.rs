//! What `state.json` counts about the runs of a profile.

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

/// Counts a start and remembers the newest engine the profile ran on.
pub(super) fn record_start(service: &Service, id: &ProfileId) {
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

/// Adds the time of a run.
pub(super) fn record_stop(service: &Service, id: &ProfileId, ran: Duration) {
    if let Ok((_, mut state)) = service.profiles.get(id) {
        state.counters.run_seconds += ran.as_secs();
        state.counters.last_stopped_at = Some(now());
        let _ = service.profiles.write_state(&mut state);
    }
}
