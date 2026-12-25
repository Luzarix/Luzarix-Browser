//! A way out whose UDP is not used: the proxy relays none, or sends it from another address than connections. The
//! engine then sees a network that blocks UDP, as many offices and hotels do.

use std::sync::Arc;

use lb_socks::Destination;

use crate::{Associating, Connecting, Resolving, Upstream, UpstreamError};

#[derive(Debug)]
struct WithoutUdp(Arc<dyn Upstream>);

/// `upstream` for connections and names alone.
pub fn without_udp(upstream: Arc<dyn Upstream>) -> Arc<dyn Upstream> {
    if upstream.carries_udp() {
        Arc::new(WithoutUdp(upstream))
    } else {
        upstream
    }
}

impl Upstream for WithoutUdp {
    fn connect<'a>(&'a self, target: &'a Destination) -> Connecting<'a> {
        self.0.connect(target)
    }

    fn associate(&self) -> Associating<'_> {
        Box::pin(async { Err(UpstreamError::UdpUnsupported) })
    }

    fn carries_udp(&self) -> bool {
        false
    }

    fn reaches_this_computer(&self) -> bool {
        self.0.reaches_this_computer()
    }

    fn resolve<'a>(&'a self, host: &'a str) -> Resolving<'a> {
        self.0.resolve(host)
    }
}
