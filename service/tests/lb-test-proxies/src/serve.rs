//! Shared parts of the test servers: the accept loop, target connections and piping.

use std::future::Future;
use std::io;
use std::net::{IpAddr, Ipv4Addr};

use lb_upstream::FixedNames;
use lb_upstream::names::addresses;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::{TcpListener, TcpStream};

use crate::{FAR, Seen, TestServer};

/// A server on `127.0.0.1` running `serve` for every connection.
pub async fn listen<F, Fut>(serve: F) -> TestServer
where
    F: Fn(TcpStream, Seen) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = io::Result<()>> + Send + 'static,
{
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let address = listener.local_addr().expect("address");
    let seen = Seen::default();
    let log = seen.clone();
    let task = tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            tokio::spawn(serve(stream, log.clone()));
        }
    });
    TestServer {
        address,
        seen,
        task,
    }
}

/// The first address of `host` by the proxy's own table (an IP address stays itself, only [`FAR`] is on this computer).
pub async fn resolve(names: &FixedNames, host: &str) -> io::Result<IpAddr> {
    let found = addresses(names, host)
        .await
        .map_err(|e| io::Error::other(e.to_string()))?[0];
    Ok(if found == FAR {
        Ipv4Addr::LOCALHOST.into()
    } else {
        found
    })
}

/// A connection to the target `host:port`.
pub async fn connect_target(names: &FixedNames, host: &str, port: u16) -> io::Result<TcpStream> {
    TcpStream::connect((resolve(names, host).await?, port)).await
}

/// Copies both ways until either side closes.
pub async fn pipe<A, B>(mut a: A, mut b: B)
where
    A: AsyncRead + AsyncWrite + Unpin,
    B: AsyncRead + AsyncWrite + Unpin,
{
    let _ = tokio::io::copy_bidirectional(&mut a, &mut b).await;
}
