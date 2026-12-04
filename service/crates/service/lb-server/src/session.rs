//! `session.hello`: version choice and the events a connection wants.

use lb_api::ErrorKind;
use lb_api::ErrorObject;
use lb_api::session::{ApiVersion, EventFilter, HelloParams, HelloResult};

use crate::errors::error;

/// API versions this server speaks, newest first.
pub const VERSIONS: [&str; 1] = ["1.0"];

/// The answer to `session.hello`, or `incompatible`.
pub fn negotiate(
    params: &HelloParams,
    service: &str,
    methods: Vec<String>,
    events: Vec<String>,
) -> Result<HelloResult, ErrorObject> {
    let chosen = VERSIONS
        .iter()
        .find(|ours| params.versions.iter().any(|theirs| theirs.0 == **ours))
        .ok_or_else(|| {
            error(
                ErrorKind::Incompatible,
                format!("this service speaks lba/1 {}", VERSIONS.join(", ")),
            )
        })?;
    Ok(HelloResult {
        version: ApiVersion(chosen.to_string()),
        service: service.to_string(),
        client: params.client.clone(),
        methods,
        events,
    })
}

/// Whether an event name matches one of the filters (`profile.state`, `page.*`).
pub fn wants(filters: &[EventFilter], event: &str) -> bool {
    filters
        .iter()
        .any(|filter| match filter.0.strip_suffix(".*") {
            Some(group) => event
                .strip_prefix(group)
                .is_some_and(|rest| rest.starts_with('.')),
            None => filter.0 == event,
        })
}
