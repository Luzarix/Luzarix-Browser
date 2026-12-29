//! The network of a running profile: its way out ([`super::way_out`]) and, for its host, a gateway listener and a route
//! token. The route ends when the run ends; nothing of the profile leaves another way.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use lb_control::route::NetworkRoute;
use lb_gateway::{DnsEndpoint, Gateway, Listener, Token};
use lb_profile_schema::ProfileId;

use super::way_out::WayOut;
use crate::service::Service;

/// A host's gateway listener and the profile's route; dropping it ends the route and its sessions.
#[derive(Debug)]
pub(crate) struct HostNetwork {
    gateway: Gateway,
    listener: Listener,
    token: Token,
    dns: DnsEndpoint,
    lan_address: Ipv4Addr,
    way: WayOut,
}

impl HostNetwork {
    /// What the engine is told.
    pub(crate) fn route(&self) -> NetworkRoute {
        NetworkRoute {
            gateway: self.listener.address(),
            token: self.token.as_str().to_string(),
        }
    }

    /// The route's token.
    pub(crate) fn token(&self) -> Token {
        self.token.clone()
    }

    /// Where the route leads.
    pub(crate) fn way_out(&self) -> &WayOut {
        &self.way
    }

    /// Every address the host's engine may connect to: the gateway and the route's DNS endpoint.
    pub(crate) fn addresses(&self) -> Vec<SocketAddr> {
        vec![self.listener.address(), self.dns.address()]
    }

    /// The device's address in its home network.
    pub(crate) fn lan_address(&self) -> IpAddr {
        self.lan_address.into()
    }

    /// The route as the host gets it at start, in its environment like the control channel's token (ADR 0008): the
    /// gateway, the route's user name, the transparent mode and the route's DNS endpoint (ADR 0006), and the
    /// device's address in its home network (WebRTC's host candidate).
    pub(crate) fn environment(&self) -> Vec<(String, String)> {
        vec![
            (
                "LUZARIX_GATEWAY".into(),
                self.listener.address().to_string(),
            ),
            (
                "LUZARIX_GATEWAY_TOKEN".into(),
                self.token.as_str().to_string(),
            ),
            ("LUZARIX_GATEWAY_MODE".into(), "transparent".into()),
            ("LUZARIX_GATEWAY_DNS".into(), self.dns.address().to_string()),
            ("LUZARIX_LAN_ADDRESS".into(), self.lan_address.to_string()),
        ]
    }
}

impl Drop for HostNetwork {
    fn drop(&mut self) {
        self.gateway.routes().remove(&self.token);
    }
}

/// Opens a listener and a route for a run of the profile `id`; without UDP when its exit is known to carry none,
/// and behind a proxy with IPv6 only when connections leave over it.
pub(crate) async fn open(
    service: &Service,
    id: &ProfileId,
    way: WayOut,
) -> Result<HostNetwork, String> {
    let (profile, state) = service.profiles.get(id).map_err(|e| e.to_string())?;
    let exit = state.resolved.exit;
    let udp = exit.as_ref().is_none_or(|exit| exit.udp);
    // Without a proxy the way out itself looks whether this computer has IPv6.
    let ipv6 = profile.network.route.is_direct()
        || exit.is_some_and(|exit| exit.ips.iter().any(IpAddr::is_ipv6));
    let way = way.carrying(udp, ipv6);
    let lan_address = lb_generator::lan_address(&profile.noise.seed);
    open_way(service, id.0.to_string(), way, Some(lan_address)).await
}

/// Opens a listener and a route `name` that goes `way`, for a device with `lan_address` in its home network.
pub(crate) async fn open_way(
    service: &Service,
    name: String,
    way: WayOut,
    lan_address: Option<Ipv4Addr>,
) -> Result<HostNetwork, String> {
    let listener = service
        .gateway
        .listen()
        .await
        .map_err(|e| format!("the gateway did not open: {e}"))?;
    let token = service.gateway.routes().add(name, way.way.clone());
    let dns = match service.gateway.dns_endpoint(&token).await {
        Ok(Some(dns)) => dns,
        Ok(None) | Err(_) => {
            service.gateway.routes().remove(&token);
            return Err("the gateway's DNS endpoint did not open".into());
        }
    };
    Ok(HostNetwork {
        gateway: service.gateway.clone(),
        listener,
        token,
        dns,
        lan_address: lan_address.unwrap_or(Ipv4Addr::LOCALHOST),
        way,
    })
}
