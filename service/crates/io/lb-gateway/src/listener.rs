//! A listener on `127.0.0.1` with a random port; every accepted connection is one session.

use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use tokio::net::TcpListener;
use tokio::task::JoinHandle;

use crate::{Shared, session};

/// A listening endpoint; stops accepting when dropped (open sessions end with their routes).
#[derive(Debug)]
pub struct Listener {
    address: SocketAddr,
    task: JoinHandle<()>,
}

impl Listener {
    /// Where the engine connects.
    pub fn address(&self) -> SocketAddr {
        self.address
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.task.abort();
    }
}

pub(crate) async fn open(shared: Arc<Shared>) -> io::Result<Listener> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
    let address = listener.local_addr()?;
    let task = tokio::spawn(accept(listener, shared));
    Ok(Listener { address, task })
}

async fn accept(listener: TcpListener, shared: Arc<Shared>) {
    loop {
        let (stream, peer) = match listener.accept().await {
            Ok(accepted) => accepted,
            Err(e) => {
                // Out of handles or a connection reset before accept: wait a moment, keep listening.
                tracing::debug!("gateway accept: {e}");
                tokio::time::sleep(Duration::from_millis(50)).await;
                continue;
            }
        };
        if !peer.ip().is_loopback() {
            continue;
        }
        let Ok(permit) = shared.sessions.clone().try_acquire_owned() else {
            tracing::warn!("gateway: session limit reached; a connection was closed");
            continue;
        };
        tokio::spawn(session::serve(stream, shared.clone(), permit));
    }
}
