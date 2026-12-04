//! `tracer.unwatch`.

use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::watch::WatchId;
use crate::common::selectors::ProfileSelector;

lb_rpc::method!(
    /// Ends a watch.
    TracerUnwatch, "tracer.unwatch", UnwatchParams => Empty
);

/// Params of `tracer.unwatch`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UnwatchParams {
    /// The profile.
    pub profile: ProfileSelector,
    /// The watch.
    pub watch: WatchId,
}
