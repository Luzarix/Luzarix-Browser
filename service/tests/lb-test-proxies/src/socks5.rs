//! A SOCKS5 proxy: no authentication or a required user name and password, CONNECT, and UDP ASSOCIATE when
//! enabled ([`crate::relay`]).

use std::io;
use std::net::Ipv4Addr;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use lb_socks::socks5::{
    AuthStatus, Command, Greeting, Method, MethodSelection, Reply, ReplyCode, Request, UserPass,
};
use lb_socks::{Address, Destination};
use lb_upstream::wire::{Parser, read_message};
use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;

use crate::serve::{connect_target, listen, pipe};
use crate::{ProxyOptions, Seen, TestServer, relay};

/// A SOCKS5 proxy.
pub async fn socks5_proxy(options: ProxyOptions) -> TestServer {
    let options = Arc::new(options);
    listen(move |stream, seen| {
        let options = options.clone();
        async move { serve(stream, &options, &seen).await }
    })
    .await
}

async fn read<T>(client: &mut TcpStream, parse: Parser<T>) -> io::Result<T> {
    read_message(client, parse)
        .await
        .map_err(|e| io::Error::other(e.to_string()))
}

/// Writes a reply with `bound`.
pub async fn reply(client: &mut TcpStream, code: ReplyCode, bound: Destination) -> io::Result<()> {
    let mut bytes = Vec::with_capacity(32);
    Reply { code, bound }
        .write(&mut bytes)
        .map_err(|e| io::Error::other(e.to_string()))?;
    client.write_all(&bytes).await
}

fn nowhere() -> Destination {
    Destination {
        address: Address::V4(Ipv4Addr::UNSPECIFIED),
        port: 0,
    }
}

/// Method selection and login; `false` when the client is turned away.
async fn admit(client: &mut TcpStream, options: &ProxyOptions) -> io::Result<bool> {
    let greeting = read(client, Greeting::parse).await?;
    let wanted = if options.login.is_some() {
        Method::UserPass
    } else {
        Method::NoAuth
    };
    let method = if greeting.methods.contains(&wanted) {
        wanted
    } else {
        Method::NoAcceptable
    };
    let mut bytes = Vec::new();
    MethodSelection { method }.write(&mut bytes);
    client.write_all(&bytes).await?;
    let Some((user, password)) = &options.login else {
        return Ok(method == Method::NoAuth);
    };
    if method != Method::UserPass {
        return Ok(false);
    }
    let login = read(client, UserPass::parse).await?;
    let success = login.username == user.as_bytes() && login.password == password.as_bytes();
    bytes.clear();
    AuthStatus { success }.write(&mut bytes);
    client.write_all(&bytes).await?;
    Ok(success)
}

async fn serve(mut client: TcpStream, options: &ProxyOptions, seen: &Seen) -> io::Result<()> {
    if !admit(&mut client, options).await? {
        return Ok(());
    }
    let request = read(&mut client, Request::parse).await?;
    match request.command {
        Command::Connect => connect(client, &request.destination, options, seen).await,
        Command::UdpAssociate if options.udp => relay::associate(client, options, seen).await,
        _ => reply(&mut client, ReplyCode::CommandNotSupported, nowhere()).await,
    }
}

/// The target's host as text.
pub fn host_of(address: &Address) -> String {
    match address {
        Address::V4(ip) => ip.to_string(),
        Address::V6(ip) => ip.to_string(),
        Address::Domain(name) => name.clone(),
    }
}

async fn connect(
    mut client: TcpStream,
    target: &Destination,
    options: &ProxyOptions,
    seen: &Seen,
) -> io::Result<()> {
    let host = host_of(&target.address);
    seen.push(format!("{host}:{}", target.port));
    let refusals = &options.refusals;
    if refusals
        .try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1))
        .is_ok()
    {
        return reply(&mut client, ReplyCode::HostUnreachable, nowhere()).await;
    }
    match connect_target(&options.names, &host, target.port).await {
        Ok(stream) => {
            reply(&mut client, ReplyCode::Succeeded, nowhere()).await?;
            pipe(client, stream).await;
            Ok(())
        }
        Err(_) => reply(&mut client, ReplyCode::ConnectionRefused, nowhere()).await,
    }
}
