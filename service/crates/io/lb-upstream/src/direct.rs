//! No proxy: the gateway reaches targets itself, names resolved by the configured resolver.

use std::io::ErrorKind;
use std::sync::Arc;

use lb_socks::Destination;

use crate::dial::dial_destination;
use crate::error::UpstreamError;
use crate::names::{Resolve, Resolving};
use crate::own_ipv6::has_ipv6;
use crate::timeouts::Timeouts;
use crate::udp::UdpAssociation;
use crate::{Associating, Connecting, Tunnel, Upstream};

/// The direct way.
#[derive(Debug)]
pub struct Direct {
    names: Arc<dyn Resolve>,
    /// `connect` of these is the limit of a target.
    timeouts: Timeouts,
}

impl Direct {
    /// Direct connections with `names` for targets' names.
    pub fn new(names: Arc<dyn Resolve>, timeouts: Timeouts) -> Direct {
        let timeouts = Timeouts {
            connect: timeouts.target,
            ..timeouts
        };
        Direct { names, timeouts }
    }
}

impl Upstream for Direct {
    fn connect<'a>(&'a self, target: &'a Destination) -> Connecting<'a> {
        Box::pin(async move {
            match dial_destination(self.names.as_ref(), target, &self.timeouts).await {
                Ok(stream) => Ok(Box::new(stream) as Tunnel),
                Err(error) => Err(of_the_target(error)),
            }
        })
    }

    fn associate(&self) -> Associating<'_> {
        Box::pin(UdpAssociation::direct(self.names.clone()))
    }

    fn carries_udp(&self) -> bool {
        true
    }

    fn carries_ipv6(&self) -> bool {
        has_ipv6()
    }

    fn reaches_this_computer(&self) -> bool {
        true
    }

    fn resolve<'a>(&'a self, host: &'a str) -> Resolving<'a> {
        self.names.resolve(host)
    }
}

/// Without a proxy the target itself said no, or did not answer.
fn of_the_target(error: UpstreamError) -> UpstreamError {
    match error {
        UpstreamError::Unreachable(e) if e.kind() == ErrorKind::ConnectionRefused => {
            UpstreamError::Refused(e.to_string())
        }
        UpstreamError::Unreachable(e) if e.kind() == ErrorKind::TimedOut => {
            UpstreamError::Timeout("connection")
        }
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use std::io::Error;

    use super::*;

    #[test]
    fn a_target_that_says_no_is_not_a_way_out_that_fails() {
        let of = |kind: ErrorKind| of_the_target(UpstreamError::Unreachable(Error::from(kind)));
        assert!(matches!(
            of(ErrorKind::ConnectionRefused),
            UpstreamError::Refused(_)
        ));
        assert!(matches!(of(ErrorKind::TimedOut), UpstreamError::Timeout(_)));
        assert!(matches!(
            of(ErrorKind::NetworkUnreachable),
            UpstreamError::Unreachable(_)
        ));
    }
}
