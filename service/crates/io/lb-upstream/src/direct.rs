//! No proxy: the gateway reaches targets itself, names resolved by the configured resolver.

use std::sync::Arc;

use lb_socks::Destination;

use crate::dial::dial_destination;
use crate::names::{Resolve, Resolving};
use crate::own_ipv6::has_ipv6;
use crate::timeouts::Timeouts;
use crate::udp::UdpAssociation;
use crate::{Associating, Connecting, Tunnel, Upstream};

/// The direct way.
#[derive(Debug)]
pub struct Direct {
    names: Arc<dyn Resolve>,
    timeouts: Timeouts,
}

impl Direct {
    /// Direct connections with `names` for targets' names.
    pub fn new(names: Arc<dyn Resolve>, timeouts: Timeouts) -> Direct {
        Direct { names, timeouts }
    }
}

impl Upstream for Direct {
    fn connect<'a>(&'a self, target: &'a Destination) -> Connecting<'a> {
        Box::pin(async move {
            let stream = dial_destination(self.names.as_ref(), target, &self.timeouts).await?;
            Ok(Box::new(stream) as Tunnel)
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
