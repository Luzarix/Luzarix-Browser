//! A stream to a site through the route's way, which fails as late as in Windows: Windows asks a closed port of another
//! computer three more times and gives a silent one up after 21 s. A proxy says no at once, or much later, and a page
//! that knows a closed port can time the answer. Without a proxy Windows itself is asked.

use std::time::Duration;

use lb_socks::Destination;
use lb_upstream::{Tunnel, Upstream, UpstreamError, UpstreamResult};
use tokio::time::Instant;

/// How long Windows waits for a silent address: three questions, 3, 6 and 12 s.
const SILENT: Duration = Duration::from_millis(21_040);
/// The pauses of Windows between its four questions to a closed port.
const PAUSES: Duration = Duration::from_secs(2);
const QUESTIONS: u32 = 4;
/// The longest way there and back that is reckoned with.
const LONGEST_WAY: Duration = Duration::from_millis(400);

/// A stream to `target`. A proxy is never asked for this computer: Chrome asks none either, and what is open on the
/// proxy's computer would show in its place.
pub(crate) async fn open(way: &dyn Upstream, target: &Destination) -> UpstreamResult<Tunnel> {
    if way.reaches_this_computer() {
        return way.connect(target).await;
    }
    if target.address.is_this_computer() {
        return Err(UpstreamError::Refused(
            "this computer is not behind the proxy".into(),
        ));
    }
    let begun = Instant::now();
    let opened = tokio::time::timeout(SILENT, twice(way, target))
        .await
        .unwrap_or(Err(UpstreamError::Timeout("connection")));
    if matches!(opened, Err(UpstreamError::Refused(_))) {
        tokio::time::sleep_until(begun + closed_port(begun.elapsed())).await;
    }
    opened
}

/// Proxies whose exits are home connections lose a target now and then: the next try takes another exit.
async fn twice(way: &dyn Upstream, target: &Destination) -> UpstreamResult<Tunnel> {
    match way.connect(target).await {
        Err(UpstreamError::Unreached(_)) => way.connect(target).await,
        opened => opened,
    }
}

/// When Windows would say that a port is closed, of which a proxy said so after `took`. An exit that is a Windows
/// computer has made the pauses itself.
fn closed_port(took: Duration) -> Duration {
    if took >= PAUSES {
        return took;
    }
    PAUSES + QUESTIONS * took.min(LONGEST_WAY)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_closed_port_takes_as_long_as_in_windows() {
        let millis = Duration::from_millis;
        // Measured on Windows 11: 2.42 s with 0.11 s there and back.
        assert_eq!(closed_port(millis(110)), millis(2_440));
        assert_eq!(closed_port(millis(0)), PAUSES);
        assert_eq!(closed_port(millis(2_100)), millis(2_100));
    }
}
