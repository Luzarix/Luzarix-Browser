//! Events of the connection to the Tor network.

use crate::methods::tor::status::TorState;

// `tor.state`: the connection to the Tor network went on, came or ended.
lb_rpc::event!(TorState, "tor.state");
