//! A SOCKS4 / 4a proxy; with a login, the user id must be its user name.

use std::io;
use std::net::Ipv4Addr;
use std::sync::Arc;

use lb_socks::socks4::{Reply4, Request4, Target4};
use lb_upstream::wire::read_message;
use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;

use crate::serve::{connect_target, listen, pipe};
use crate::{ProxyOptions, Seen, TestServer};

/// A SOCKS4 / 4a proxy.
pub async fn socks4_proxy(options: ProxyOptions) -> TestServer {
    let options = Arc::new(options);
    listen(move |stream, seen| {
        let options = options.clone();
        async move { serve(stream, &options, &seen).await }
    })
    .await
}

async fn reply(client: &mut TcpStream, code: u8) -> io::Result<()> {
    let mut bytes = Vec::with_capacity(8);
    Reply4 {
        code,
        port: 0,
        ip: Ipv4Addr::UNSPECIFIED,
    }
    .write(&mut bytes);
    client.write_all(&bytes).await
}

async fn serve(mut client: TcpStream, options: &ProxyOptions, seen: &Seen) -> io::Result<()> {
    let request = read_message(&mut client, Request4::parse)
        .await
        .map_err(|e| io::Error::other(e.to_string()))?;
    if let Some((user, _)) = &options.login
        && request.user_id != user.as_bytes()
    {
        return reply(&mut client, 0x5D).await;
    }
    let host = match &request.target {
        Target4::Ip(ip) => ip.to_string(),
        Target4::Domain(name) => name.clone(),
    };
    seen.push(format!("{host}:{}", request.port));
    match connect_target(&options.names, &host, request.port).await {
        Ok(target) => {
            reply(&mut client, Reply4::GRANTED).await?;
            pipe(client, target).await;
            Ok(())
        }
        Err(_) => reply(&mut client, 0x5B).await,
    }
}
