//! The API over the network (`docs/reference/api.md`, "Remote access"): a WebSocket listener with the same connections behind
//! it as the local endpoint. A connection passes, in this order: a place ([`admission`]), TLS beyond loopback
//! ([`tls`]), the request's host and origin ([`handshake`]), the token in `session.hello` ([`token`]).

pub mod admission;
mod handshake;
mod socket;
pub mod tls;
pub(crate) mod token;

use std::io;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use futures_util::StreamExt;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use tokio::task::{JoinHandle, JoinSet};
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::handshake::server::{Request, Response};

use self::admission::{Admission, Waiting};
use self::handshake::Doorkeeper;
use self::socket::{Bytes, Socket, SocketReader, SocketWriter};
use self::tls::{Acceptor, TlsIdentity};
use crate::access::Access;
use crate::connection::serve;
use crate::server::Shared;
use crate::terms::{Ending, Limits, Terms};
use crate::transport::End;

pub use self::token::AccessToken;

/// How long open connections may take to end when the listener closes.
const CLOSE_WITHIN: Duration = Duration::from_secs(3);

/// How and for whom to listen.
#[derive(Debug, Clone)]
pub struct NetworkSettings {
    /// The address; port 0 takes a free one.
    pub address: SocketAddr,
    /// The token clients present.
    pub token: AccessToken,
    /// The certificate; an address beyond loopback needs one.
    pub tls: Option<TlsIdentity>,
    /// Origins of the web pages that may connect.
    pub origins: Vec<String>,
    /// Names of this computer a client may use besides `localhost` and addresses.
    pub host_names: Vec<String>,
    /// Limits of a client.
    pub limits: Limits,
}

/// Whether an address is of this computer alone.
pub fn is_loopback(address: IpAddr) -> bool {
    address.to_canonical().is_loopback()
}

/// The clients of one token: replaced as a whole.
#[derive(Debug)]
struct Period {
    token: Arc<AccessToken>,
    ending: watch::Sender<Option<End>>,
}

impl Period {
    fn new(token: AccessToken) -> Period {
        Period {
            token: Arc::new(token),
            ending: watch::Sender::new(None),
        }
    }
}

/// A listener that is open to the network. Dropping it closes it too, without waiting for the clients.
#[derive(Debug)]
pub struct NetworkAccess {
    address: SocketAddr,
    entrance: Arc<Entrance>,
    stop: watch::Sender<Option<End>>,
    accepting: JoinHandle<()>,
}

impl NetworkAccess {
    /// The address and the port it listens on.
    pub fn address(&self) -> SocketAddr {
        self.address
    }

    /// Connected clients.
    pub fn clients(&self) -> usize {
        self.entrance.admission.clients()
    }

    /// Asks for another token from now on; clients that showed the old one are disconnected.
    pub fn replace_token(&self, token: AccessToken) {
        let old = std::mem::replace(&mut *self.entrance.period(), Period::new(token));
        old.ending.send_replace(Some(End::Revoked));
    }

    /// Stops listening, disconnects the clients and waits until they are gone.
    pub async fn close(self) {
        self.stop.send_replace(Some(End::Stopped));
        let ending = self.entrance.period().ending.clone();
        ending.send_replace(Some(End::Stopped));
        let _ = self.accepting.await;
    }
}

/// Opens a listener.
pub(crate) async fn listen(
    settings: NetworkSettings,
    shared: Arc<Shared>,
) -> io::Result<NetworkAccess> {
    if settings.tls.is_none() && !is_loopback(settings.address.ip()) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "beyond loopback only with TLS",
        ));
    }
    let tls = settings.tls.as_ref().map(Acceptor::new).transpose()?;
    let listener = TcpListener::bind(settings.address).await?;
    let address = listener.local_addr()?;
    let (stop, stopped) = watch::channel(None);
    let entrance = Arc::new(Entrance {
        admission: Arc::default(),
        doorkeeper: Doorkeeper {
            origins: settings.origins,
            host_names: settings.host_names,
        },
        tls,
        limits: settings.limits,
        period: Mutex::new(Period::new(settings.token)),
        shared,
    });
    let accepting = tokio::spawn(accept(listener, entrance.clone(), Ending(Some(stopped))));
    Ok(NetworkAccess {
        address,
        entrance,
        stop,
        accepting,
    })
}

async fn accept(listener: TcpListener, entrance: Arc<Entrance>, mut stop: Ending) {
    let mut open = JoinSet::new();
    loop {
        tokio::select! {
            _ = stop.ended() => break,
            Some(_) = open.join_next() => {}
            accepted = listener.accept() => match accepted {
                Ok((socket, peer)) => {
                    if let Some(place) = entrance.admission.enter(peer.ip()) {
                        open.spawn(entrance.clone().admit(socket, peer.ip(), place));
                    }
                }
                Err(problem) => {
                    tracing::debug!(%problem, "network client not accepted");
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            },
        }
    }
    drop(listener);
    let _ = timeout(CLOSE_WITHIN, async {
        while open.join_next().await.is_some() {}
    })
    .await;
}

/// What a new connection meets.
struct Entrance {
    admission: Arc<Admission>,
    doorkeeper: Doorkeeper,
    tls: Option<Acceptor>,
    limits: Limits,
    period: Mutex<Period>,
    shared: Arc<Shared>,
}

impl std::fmt::Debug for Entrance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Entrance").finish_non_exhaustive()
    }
}

impl Entrance {
    fn period(&self) -> MutexGuard<'_, Period> {
        self.period.lock().unwrap_or_else(PoisonError::into_inner)
    }

    async fn admit(self: Arc<Self>, socket: TcpStream, peer: IpAddr, place: Waiting) {
        let own = socket.local_addr().map(|own| own.ip());
        let same_computer = is_loopback(peer) || own.is_ok_and(|own| own == peer);
        let Ok(Some(socket)) = timeout(self.limits.hello, self.open(socket)).await else {
            return;
        };
        let (writer, stream) = socket.split();
        let silence = self.limits.silence();
        let (token, ending) = {
            let period = self.period();
            (period.token.clone(), period.ending.subscribe())
        };
        let terms = Terms {
            access: Access::Network { same_computer },
            token: Some(token),
            limits: Some(self.limits),
            waiting: Some(place),
            ending: Ending(Some(ending)),
        };
        let reader = SocketReader { stream, silence };
        let end = serve(reader, SocketWriter(writer), terms, self.shared.clone()).await;
        if end == End::Refused {
            tracing::warn!(%peer, "a network client was refused: no valid session.hello");
        }
    }

    /// The handshakes; `None` when the client is not let in.
    #[allow(clippy::result_large_err)] // the shape of tungstenite's callback
    async fn open(&self, socket: TcpStream) -> Option<Socket> {
        let _ = socket.set_nodelay(true);
        let bytes: Box<dyn Bytes> = match &self.tls {
            Some(tls) => tls.accept(socket).await.ok()?,
            None => Box::new(socket),
        };
        let check =
            |request: &Request, response: Response| self.doorkeeper.check(request, response);
        tokio_tungstenite::accept_hdr_async_with_config(bytes, check, Some(socket::config()))
            .await
            .ok()
    }
}
