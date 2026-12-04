//! The server: shared state and the accept loop on the service's endpoint.

use std::io;
use std::sync::Arc;

use lb_platform::pipe::PipeServer;

use crate::dispatch::MethodTable;
use crate::events::EventHub;
use crate::request_ids::RequestCache;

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
        }
    }

    /// Serves one already connected stream (any transport) until it closes.
    pub async fn serve_stream<S>(&self, stream: S)
    where
        S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Send + 'static,
    {
        crate::connection::serve(stream, self.shared.clone()).await;
    }

    /// Number of open connections.
    pub fn connections(&self) -> usize {
        self.shared
            .connections
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Accepts clients on `endpoint` forever, one task per connection.
    pub async fn run(&self, mut endpoint: PipeServer) -> io::Result<()> {
        loop {
            let stream = endpoint.accept().await?;
            let server = self.clone();
            tokio::spawn(async move { server.serve_stream(stream).await });
        }
    }
}
