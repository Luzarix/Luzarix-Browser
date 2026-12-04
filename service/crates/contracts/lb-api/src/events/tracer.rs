//! Events of the page model.

use lb_profile_schema::ProfileId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::common::selectors::PageId;
use crate::methods::tracer::watch::WatchId;

/// `tracer.changed`: the model of a watched page changed; `tracer.diff` from the last revision gets the changes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TracerChanged {
    /// The profile.
    pub profile: ProfileId,
    /// The page.
    pub page: PageId,
    /// The watch.
    pub watch: WatchId,
    /// New revision.
    pub revision: u64,
}
lb_rpc::event!(TracerChanged, "tracer.changed");
