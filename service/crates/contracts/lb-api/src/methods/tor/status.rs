//! `tor.status`, and the payload of `tor.state`.

use lb_rpc::Empty;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

lb_rpc::method!(
    /// How the program is connected to the Tor network. Every change follows as `tor.state`.
    TorStatus, "tor.status", Empty => TorState
);

/// The connection to the Tor network.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TorState {
    /// Where it stands.
    pub stage: TorStage,
    /// How much of the way to `ready` is done, 0 to 100.
    #[serde(default)]
    #[schemars(range(max = 100))]
    pub percent: u8,
    /// What holds it up while `connecting` (it goes on trying), or why it was given up (`failed`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub problem: Option<TorProblem>,
    /// The problem in the words of the Tor client, in English.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// The stages of the connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TorStage {
    /// No profile needs it.
    #[default]
    Off,
    /// On the way: the list of relays is fetched, the first relay is reached.
    Connecting,
    /// Profiles can go through it.
    Ready,
    /// It could not connect (`problem`); the next profile that needs it tries again.
    Failed,
}

/// Why there is no connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TorProblem {
    /// This computer has no connection to the internet.
    Offline,
    /// The internet is there, and the way to Tor is closed: the network or the provider does not let it through.
    Blocked,
    /// This computer's clock is wrong.
    Clock,
    /// Something else (`detail`).
    Other,
}
