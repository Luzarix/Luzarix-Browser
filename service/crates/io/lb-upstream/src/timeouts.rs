//! Time limits of the steps of a connection.

use std::future::Future;
use std::time::Duration;

use crate::error::{UpstreamError, UpstreamResult};

/// Time limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timeouts {
    /// Name resolution, and the TCP connection to each address of the proxy server (direct mode: of the target).
    pub connect: Duration,
    /// The proxy's part: TLS, authentication and the proxy's own connection to the target.
    pub handshake: Duration,
}

impl Default for Timeouts {
    fn default() -> Self {
        Timeouts {
            connect: Duration::from_secs(10),
            handshake: Duration::from_secs(30),
        }
    }
}

/// `future`, or [`UpstreamError::Timeout`] naming `step` after `limit`.
pub async fn within<T>(
    limit: Duration,
    step: &'static str,
    future: impl Future<Output = UpstreamResult<T>>,
) -> UpstreamResult<T> {
    tokio::time::timeout(limit, future)
        .await
        .map_err(|_| UpstreamError::Timeout(step))?
}
