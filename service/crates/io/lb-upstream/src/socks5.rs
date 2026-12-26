//! SOCKS5 proxies (RFC 1928): no authentication or user name and password (RFC 1929), CONNECT with the target's
//! name unresolved, UDP ASSOCIATE.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;

use lb_socks::socks5::{
    AuthStatus, Command, Greeting, Method, MethodSelection, Reply, ReplyCode, Request, UserPass,
};
use lb_socks::{Address, Destination};
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::endpoint::{Credentials, Endpoint};
use crate::error::{UpstreamError, UpstreamResult};
use crate::names::addresses;
use crate::ready::Ready;
use crate::timeouts::within;
use crate::udp::UdpAssociation;
use crate::wire::read_message;
use crate::{Associating, Connecting, Tunnel, Upstream};

/// A SOCKS5 proxy.
#[derive(Debug)]
pub struct Socks5 {
    endpoint: Endpoint,
    ready: Arc<Ready>,
}

impl Socks5 {
    /// A proxy at `endpoint`; `ready` connections wait there logged in while it is used.
    pub fn new(endpoint: Endpoint, ready: usize) -> Socks5 {
        let ready = Ready::at(endpoint.clone(), ready);
        Socks5 { endpoint, ready }
    }

    /// A connection to the proxy, logged in, after `command` for `target` was granted; returns the bound address.
    async fn open(
        &self,
        command: Command,
        target: &Destination,
    ) -> UpstreamResult<(TcpStream, Destination)> {
        let limit = self.endpoint.timeouts.handshake;
        if let Some(mut stream) = self.ready.take() {
            let asked = request(&mut stream, command, target);
            match within(limit, "proxy handshake", asked).await {
                // The proxy closed it just then and asked nobody for the target.
                Err(UpstreamError::Protocol(_) | UpstreamError::Io(_)) => {}
                answered => return answered.map(|bound| (stream, bound)),
            }
        }
        let mut stream = self.ready.open().await?;
        let asked = request(&mut stream, command, target);
        let bound = within(limit, "proxy handshake", asked).await?;
        Ok((stream, bound))
    }

    async fn tunnel(&self, target: &Destination) -> UpstreamResult<Tunnel> {
        let (stream, _) = self.open(Command::Connect, target).await?;
        Ok(Box::new(stream))
    }

    async fn association(&self) -> UpstreamResult<UdpAssociation> {
        let anywhere = Destination {
            address: Address::V4(Ipv4Addr::UNSPECIFIED),
            port: 0,
        };
        let (control, bound) = self.open(Command::UdpAssociate, &anywhere).await?;
        let relay = self.relay_address(&control, &bound).await?;
        UdpAssociation::relayed(control, relay).await
    }

    /// Where the relay listens: its bound address, or the proxy server's own address when the relay names none.
    async fn relay_address(
        &self,
        control: &TcpStream,
        bound: &Destination,
    ) -> UpstreamResult<SocketAddr> {
        let ip = match &bound.address {
            Address::V4(ip) if !ip.is_unspecified() => IpAddr::V4(*ip),
            Address::V6(ip) if !ip.is_unspecified() => IpAddr::V6(*ip),
            Address::V4(_) | Address::V6(_) => control.peer_addr()?.ip(),
            Address::Domain(name) => {
                let lookup = addresses(self.endpoint.names.as_ref(), name);
                within(self.endpoint.timeouts.connect, "name resolution", lookup).await?[0]
            }
        };
        Ok(SocketAddr::new(ip, bound.port))
    }
}

impl Upstream for Socks5 {
    fn connect<'a>(&'a self, target: &'a Destination) -> Connecting<'a> {
        Box::pin(self.tunnel(target))
    }

    fn associate(&self) -> Associating<'_> {
        Box::pin(self.association())
    }

    fn carries_udp(&self) -> bool {
        true
    }
}

/// Method selection and, when the proxy asks for it, the user name and password.
pub async fn negotiate<S>(stream: &mut S, credentials: Option<&Credentials>) -> UpstreamResult<()>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let methods = match credentials {
        Some(_) => vec![Method::NoAuth, Method::UserPass],
        None => vec![Method::NoAuth],
    };
    let mut bytes = Vec::with_capacity(8);
    Greeting { methods }
        .write(&mut bytes)
        .map_err(|e| UpstreamError::Protocol(e.to_string()))?;
    stream.write_all(&bytes).await?;
    let selection = read_message(stream, MethodSelection::parse).await?;
    match (selection.method, credentials) {
        (Method::NoAuth, _) => Ok(()),
        (Method::UserPass, Some(login)) => log_in(stream, login).await,
        (Method::NoAcceptable, None) => Err(UpstreamError::Auth(
            "the proxy wants a user name and password".into(),
        )),
        (Method::NoAcceptable, Some(_)) => Err(UpstreamError::Auth(
            "the proxy accepts none of the offered methods".into(),
        )),
        (other, _) => Err(UpstreamError::Protocol(format!(
            "the proxy chose a method that was not offered: {other:?}"
        ))),
    }
}

async fn log_in<S>(stream: &mut S, login: &Credentials) -> UpstreamResult<()>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let mut bytes = Vec::with_capacity(16 + login.username.len() + login.password.len());
    UserPass {
        username: login.username.clone().into_bytes(),
        password: login.password.clone().into_bytes(),
    }
    .write(&mut bytes)
    .map_err(|e| UpstreamError::Auth(e.to_string()))?;
    stream.write_all(&bytes).await?;
    let status = read_message(stream, AuthStatus::parse).await?;
    if status.success {
        Ok(())
    } else {
        Err(UpstreamError::Auth("wrong user name or password".into()))
    }
}

/// Sends a request and reads the reply; returns the bound address on success.
pub async fn request<S>(
    stream: &mut S,
    command: Command,
    target: &Destination,
) -> UpstreamResult<Destination>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let mut bytes = Vec::with_capacity(32);
    Request {
        command,
        destination: target.clone(),
    }
    .write(&mut bytes)
    .map_err(|e| UpstreamError::Refused(e.to_string()))?;
    stream.write_all(&bytes).await?;
    let reply = read_message(stream, Reply::parse).await?;
    match reply.code {
        ReplyCode::Succeeded => Ok(reply.bound),
        code @ (ReplyCode::GeneralFailure
        | ReplyCode::NetworkUnreachable
        | ReplyCode::HostUnreachable
        | ReplyCode::TtlExpired) => Err(UpstreamError::Unreached(format!("SOCKS5 {code:?}"))),
        code => Err(UpstreamError::Refused(format!("SOCKS5 {code:?}"))),
    }
}
