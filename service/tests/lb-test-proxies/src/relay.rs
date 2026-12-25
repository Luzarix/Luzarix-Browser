//! The UDP relay of the SOCKS5 test proxy: one association per control connection, ended when it closes.

use std::io;
use std::net::{IpAddr, SocketAddr};

use lb_socks::socks5::{ReplyCode, UdpHeader};
use lb_socks::{Address, Destination};
use tokio::io::AsyncReadExt;
use tokio::net::{TcpStream, UdpSocket};

use crate::serve::resolve;
use crate::socks5::{host_of, reply};
use crate::{ProxyOptions, Seen, one_less};

fn destination(from: SocketAddr) -> Destination {
    let address = match from.ip() {
        IpAddr::V4(ip) => Address::V4(ip),
        IpAddr::V6(ip) => Address::V6(ip),
    };
    Destination {
        address,
        port: from.port(),
    }
}

/// Serves UDP ASSOCIATE on `control` until the client closes it.
pub async fn associate(
    mut control: TcpStream,
    options: &ProxyOptions,
    seen: &Seen,
) -> io::Result<()> {
    let relay = UdpSocket::bind("127.0.0.1:0").await?;
    let outbound = UdpSocket::bind("127.0.0.1:0").await?;
    reply(
        &mut control,
        ReplyCode::Succeeded,
        destination(relay.local_addr()?),
    )
    .await?;
    let mut client: Option<SocketAddr> = None;
    let mut from_client = vec![0u8; 65_536];
    let mut from_target = vec![0u8; 65_536];
    let mut wrapped = Vec::with_capacity(65_536);
    let mut sink = [0u8; 16];
    loop {
        tokio::select! {
            read = control.read(&mut sink) => {
                if matches!(read, Ok(0) | Err(_)) {
                    return Ok(());
                }
            }
            got = relay.recv_from(&mut from_client) => {
                let (size, from) = got?;
                client = Some(from);
                let Ok((header, used)) = UdpHeader::parse(&from_client[..size]) else { continue };
                let host = host_of(&header.destination.address);
                seen.push(format!("udp {host}:{}", header.destination.port));
                if let Ok(ip) = resolve(&options.names, &host).await {
                    let to = SocketAddr::new(ip, header.destination.port);
                    outbound.send_to(&from_client[used..size], to).await?;
                }
            }
            got = outbound.recv_from(&mut from_target) => {
                let (size, from) = got?;
                let Some(client) = client else { continue };
                wrapped.clear();
                wrapped.extend_from_slice(&[0, 0, 0]);
                destination(from).write(&mut wrapped).map_err(|e| io::Error::other(e.to_string()))?;
                wrapped.extend_from_slice(&from_target[..size]);
                relay.send_to(&wrapped, client).await?;
                if one_less(&options.short_udp) {
                    return Ok(());
                }
            }
        }
    }
}
