//! SOCKS4 and SOCKS4a proxies (TCP only). SOCKS4a sends the target's name; SOCKS4 carries only IPv4 addresses, so
//! a name is resolved here first (by the endpoint's resolver of target names). The user name, when given, is the SOCKS4 user id.

use std::net::IpAddr;

use lb_socks::socks4::{Command4, Reply4, Request4, Target4};
use lb_socks::{Address, Destination};
use tokio::io::AsyncWriteExt;

use crate::endpoint::Endpoint;
use crate::error::{UpstreamError, UpstreamResult};
use crate::timeouts::within;
use crate::wire::read_message;
use crate::{Associating, Connecting, Tunnel, Upstream};

/// Reply codes of a failed identity check (the proxy's `identd` lookup or user id).
const IDENTITY_FAILED: [u8; 2] = [0x5C, 0x5D];

/// A SOCKS4 or SOCKS4a proxy.
#[derive(Debug)]
pub struct Socks4 {
    endpoint: Endpoint,
    names_at_proxy: bool,
}

impl Socks4 {
    /// A proxy at `endpoint`; `names_at_proxy` = SOCKS4a.
    pub fn new(endpoint: Endpoint, names_at_proxy: bool) -> Socks4 {
        Socks4 {
            endpoint,
            names_at_proxy,
        }
    }

    async fn target(&self, target: &Destination) -> UpstreamResult<Target4> {
        match &target.address {
            Address::V4(ip) => Ok(Target4::Ip(*ip)),
            Address::V6(_) => Err(UpstreamError::Refused(
                "SOCKS4 carries only IPv4 addresses".into(),
            )),
            Address::Domain(name) if self.names_at_proxy => Ok(Target4::Domain(name.clone())),
            Address::Domain(name) => {
                let limit = self.endpoint.timeouts.connect;
                let ips = within(
                    limit,
                    "name resolution",
                    self.endpoint.targets.resolve(name),
                )
                .await?;
                ips.into_iter()
                    .find_map(|ip| match ip {
                        IpAddr::V4(v4) => Some(Target4::Ip(v4)),
                        IpAddr::V6(_) => None,
                    })
                    .ok_or_else(|| UpstreamError::Resolve(format!("{name}: no IPv4 address")))
            }
        }
    }

    async fn tunnel(&self, target: &Destination) -> UpstreamResult<Tunnel> {
        let target4 = self.target(target).await?;
        let mut stream = self.endpoint.dial().await?;
        let request = Request4 {
            command: Command4::Connect,
            port: target.port,
            target: target4,
            user_id: self
                .endpoint
                .credentials
                .as_ref()
                .map(|c| c.username.clone().into_bytes())
                .unwrap_or_default(),
        };
        let mut bytes = Vec::with_capacity(32);
        request
            .write(&mut bytes)
            .map_err(|e| UpstreamError::Refused(e.to_string()))?;
        within(self.endpoint.timeouts.handshake, "proxy handshake", async {
            stream.write_all(&bytes).await?;
            let reply = read_message(&mut stream, Reply4::parse).await?;
            match reply.code {
                Reply4::GRANTED => Ok(()),
                code if IDENTITY_FAILED.contains(&code) => Err(UpstreamError::Auth(format!(
                    "the proxy rejected the user id (code {code:#04x})"
                ))),
                code => Err(UpstreamError::Refused(format!("SOCKS4 code {code:#04x}"))),
            }
        })
        .await?;
        Ok(Box::new(stream))
    }
}

impl Upstream for Socks4 {
    fn connect<'a>(&'a self, target: &'a Destination) -> Connecting<'a> {
        Box::pin(self.tunnel(target))
    }

    fn associate(&self) -> Associating<'_> {
        Box::pin(async { Err(UpstreamError::UdpUnsupported) })
    }

    fn carries_udp(&self) -> bool {
        false
    }
}
