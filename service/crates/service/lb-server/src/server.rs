//! The server: shared state and the accept loop on the service's endpoint; the network has its own ([`crate::network`]).

use std::io;
use std::sync::Arc;
use std::time::Duration;

use lb_platform::pipe::PipeServer;
use tokio::sync::watch;

use crate::connection::serve;
use crate::dispatch::MethodTable;
use crate::events::EventHub;
use crate::network::{NetworkAccess, NetworkSettings};
use crate::request_ids::RequestCache;
use crate::terms::{Ending, Terms};
use crate::transport::{End, lines};

/// The rest after the system gave no place for the next client.
const REST: Duration = Duration::from_millis(100);

/// State shared by every connection.
#[derive(Debug)]
pub struct Shared {
    /// `lbd/<version>`.
    pub service: String,
    /// The handlers.
    pub methods: MethodTable,
    /// Event fan-out.
    pub events: Arc<EventHub>,
    /// Answers by request id.
    pub request_ids: RequestCache,
    /// Open connections.
    pub connections: std::sync::atomic::AtomicUsize,
}

impl Shared {
    pub(crate) fn method_names(&self) -> Vec<String> {
        let mut names = vec!["session.hello".to_string()];
        names.extend(self.methods.names());
        names
    }

    pub(crate) fn event_names(&self) -> Vec<String> {
        lb_api::events::EVENTS
            .iter()
            .map(|entry| entry.name.to_string())
            .collect()
    }
}

/// The API server.
#[derive(Debug, Clone)]
pub struct Server {
    shared: Arc<Shared>,
    /// Ends the connections of this computer; each holds a receiver until its last answer is written.
    ending: Arc<watch::Sender<Option<End>>>,
}

impl Server {
    /// A server with the service's handlers and event hub.
    pub fn new(service: impl Into<String>, methods: MethodTable, events: Arc<EventHub>) -> Server {
        let shared = Shared {
            service: service.into(),
            methods,
            events,
            request_ids: RequestCache::default(),
            connections: Default::default(),
        };
        Server {
            shared: Arc::new(shared),
            ending: Arc::new(watch::channel(None).0),
        }
    }

    /// Serves one already connected stream of a program on this computer until it closes.
    pub async fn serve_stream<S>(&self, stream: S)
    where
        S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Send + 'static,
    {
        let (incoming, outgoing) = lines(stream);
        let terms = Terms::local(Ending(Some(self.ending.subscribe())));
        serve(incoming, outgoing, terms, self.shared.clone()).await;
    }

    /// Ends the connections of this computer: no more requests are read, and the calls that run have `patience` to
    /// answer. The one that asked the service to end gets its answer this way.
    pub async fn finish(&self, patience: Duration) {
        self.ending.send_replace(Some(End::Stopped));
        let _ = tokio::time::timeout(patience, self.ending.closed()).await;
    }

    /// Listens to the network (WebSocket) until the returned access is closed. An address beyond loopback without
    /// TLS is refused.
    pub async fn listen(&self, settings: NetworkSettings) -> io::Result<NetworkAccess> {
        crate::network::listen(settings, self.shared.clone()).await
    }

    /// Number of open connections.
    pub fn connections(&self) -> usize {
        self.shared
            .connections
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Accepts clients on `endpoint` forever, one task per connection. The system may refuse another place for a
    /// moment (no free handles): the service waits and goes on, since without this loop nobody reaches it any more.
    pub async fn run(&self, mut endpoint: PipeServer) {
        loop {
            match endpoint.accept().await {
                Ok(stream) => {
                    let server = self.clone();
                    tokio::spawn(async move { server.serve_stream(stream).await });
                }
                Err(problem) => {
                    tracing::warn!(%problem, "client not accepted");
                    tokio::time::sleep(REST).await;
                }
            }
        }
    }
}
