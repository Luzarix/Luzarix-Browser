//! One client connection: a reader that handles requests concurrently and a writer task for answers and events.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use lb_api::session::{HelloParams, SessionHello};
use lb_api::{ErrorKind, ErrorObject, local_only};
use lb_rpc::{Method, Request};
use serde_json::Value;
use tokio::sync::{Semaphore, mpsc, watch};
use tokio::time::timeout;

use crate::answers::{answer, failure, outcome_from, outcome_value};
use crate::dispatch::CallContext;
use crate::errors::{error, invalid_params};
use crate::framing::FrameError;
use crate::network::admission::Admitted;
use crate::server::Shared;
use crate::session::negotiate;
use crate::terms::{Ending, Terms};
use crate::transport::{End, Incoming, Outgoing};
use crate::writer::write;

static CONNECTIONS: AtomicU64 = AtomicU64::new(1);

/// How long the last answers may take to reach a network client whose connection ends.
const LAST_WORDS: Duration = Duration::from_secs(2);

/// Serves one connection until it ends; answers why it did.
pub(crate) async fn serve<I: Incoming, O: Outgoing>(
    incoming: I,
    outgoing: O,
    terms: Terms,
    shared: Arc<Shared>,
) -> End {
    let limits = terms.limits;
    let mut ending = terms.ending.clone();
    let (sender, queue) = mpsc::channel(crate::events::QUEUE);
    let (over, ended) = watch::channel(None);
    let ended = Ending(limits.is_some().then_some(ended));
    let mut writer = tokio::spawn(write(outgoing, queue, limits, ended));
    let mut session = Session::new(sender, terms, shared);
    let end = tokio::select! {
        end = session.run(incoming) => end,
        end = ending.ended() => end,
        _ = &mut writer => return End::Left,
    };
    // The writer sends what is queued. A local client gets the answers of its running calls too, one of the network
    // does not hold its place for them. The reason goes first: without the session the queue may end at once.
    over.send_replace(Some(end));
    drop(session);
    if limits.is_none() {
        let _ = writer.await;
    } else if timeout(LAST_WORDS, &mut writer).await.is_err() {
        writer.abort();
    }
    end
}

/// The reader's side of a connection; dropping it takes the connection off the server.
struct Session {
    connection: u64,
    sender: mpsc::Sender<Vec<u8>>,
    terms: Terms,
    /// Places for calls handled at once.
    calls: Arc<Semaphore>,
    /// Counts a network client while it is connected.
    admitted: Option<Admitted>,
    shared: Arc<Shared>,
}

impl Drop for Session {
    fn drop(&mut self) {
        self.shared.events.unsubscribe(self.connection);
        self.shared.connections.fetch_sub(1, Ordering::Relaxed);
    }
}

impl Session {
    fn new(sender: mpsc::Sender<Vec<u8>>, terms: Terms, shared: Arc<Shared>) -> Session {
        shared.connections.fetch_add(1, Ordering::Relaxed);
        let calls = terms.limits.map_or(Semaphore::MAX_PERMITS, |l| l.calls);
        Session {
            connection: CONNECTIONS.fetch_add(1, Ordering::Relaxed),
            sender,
            terms,
            calls: Arc::new(Semaphore::new(calls)),
            admitted: None,
            shared,
        }
    }

    async fn run(&mut self, mut incoming: impl Incoming) -> End {
        let opened = match self.terms.limits {
            None => self.open(&mut incoming).await,
            Some(limits) => timeout(limits.hello, self.open(&mut incoming))
                .await
                .unwrap_or(Err(End::Silent)),
        };
        let client = match opened {
            Ok(client) => client,
            Err(end) => return end,
        };
        loop {
            match self.request(&mut incoming).await {
                Ok(Some(request)) => self.dispatch(request, client.clone()).await,
                Ok(None) => {}
                Err(end) => return end,
            }
        }
    }

    /// The next request; `Ok(None)` when the message was none (it is answered here).
    async fn request(&self, incoming: &mut impl Incoming) -> Result<Option<Request>, End> {
        let message = match incoming.next().await {
            Ok(Some(message)) => message,
            Ok(None) | Err(FrameError::Io(_)) => return Err(End::Left),
            Err(FrameError::TooLong) => {
                let problem = error(ErrorKind::ParseError, "message over 4 MiB");
                self.send(failure(problem)).await;
                return Err(End::TooLong);
            }
        };
        match serde_json::from_slice(&message) {
            Ok(request) => Ok(Some(request)),
            Err(problem) => {
                let kind = if serde_json::from_slice::<Value>(&message).is_ok() {
                    ErrorKind::InvalidRequest
                } else {
                    ErrorKind::ParseError
                };
                let problem = error(kind, "not a request").with_detail(problem.to_string());
                self.send(failure(problem)).await;
                Ok(None)
            }
        }
    }

    /// Waits for a valid `session.hello`; the client's name. A network client has one try.
    async fn open(&mut self, incoming: &mut impl Incoming) -> Result<String, End> {
        loop {
            if let Some(request) = self.request(incoming).await? {
                match self.hello(&request) {
                    Ok((params, result)) => {
                        // The answer goes first, then the events.
                        self.send(answer(&request, Ok(result))).await;
                        self.shared.events.subscribe(
                            self.connection,
                            params.events,
                            self.sender.clone(),
                        );
                        self.admitted = self.terms.waiting.take().map(|place| place.admit());
                        return Ok(params.client.0);
                    }
                    Err(problem) => {
                        // The versions are compared after the token: such a client has the right one.
                        let guess = problem.data.kind != ErrorKind::Incompatible;
                        if let Some(place) = self.terms.waiting.as_ref().filter(|_| guess) {
                            // Counted before the client knows, or quick guesses would overtake the count.
                            place.failed();
                        }
                        self.send(answer(&request, Err(problem))).await;
                    }
                }
            }
            if self.terms.access.is_network() {
                return Err(End::Refused);
            }
        }
    }

    fn hello(&self, request: &Request) -> Result<(HelloParams, Value), ErrorObject> {
        if request.method != SessionHello::NAME {
            let message = "the first request must be session.hello";
            return Err(error(ErrorKind::InvalidRequest, message));
        }
        let params: HelloParams =
            serde_json::from_value(request.params.clone().unwrap_or_default())
                .map_err(|problem| invalid_params(SessionHello::NAME, problem))?;
        if let Some(token) = &self.terms.token {
            let offered = params.token.as_ref().map_or("", |token| token.0.as_str());
            if !token.matches(offered) {
                return Err(error(ErrorKind::Unauthorized, "no valid token"));
            }
        }
        let mut methods = self.shared.method_names();
        if self.terms.access.is_network() {
            methods.retain(|name| !local_only::always(name));
        }
        let events = self.shared.event_names();
        let result = negotiate(&params, &self.shared.service, methods, events)?;
        Ok((params, serde_json::to_value(result).unwrap_or_default()))
    }

    /// Handles a call in a task of its own, once there is a place for it.
    async fn dispatch(&self, request: Request, client: String) {
        let Ok(place) = self.calls.clone().acquire_owned().await else {
            return;
        };
        let context = CallContext {
            client,
            connection: self.connection,
            access: self.terms.access,
            request_id: request.request_id.clone(),
        };
        let (sender, shared) = (self.sender.clone(), self.shared.clone());
        tokio::spawn(async move {
            let outcome = call(&shared, context, &request).await;
            let _ = sender.send(answer(&request, outcome)).await;
            drop(place);
        });
    }

    async fn send(&self, message: Vec<u8>) {
        let _ = self.sender.send(message).await;
    }
}

/// The outcome of a call: a remembered one for a repeated request id. A network client never gets an answer that was
/// given to a local one.
async fn call(
    shared: &Shared,
    context: CallContext,
    request: &Request,
) -> Result<Value, ErrorObject> {
    let network = context.access.is_network();
    let id = request.request_id.as_ref().map(|id| id.0.as_str());
    if let Some(known) = id.and_then(|id| shared.request_ids.get(network, id)) {
        return outcome_from(known);
    }
    let params = request.params.clone();
    let outcome = shared.methods.call(&request.method, context, params).await;
    if let Some(id) = id {
        shared.request_ids.put(network, id, outcome_value(&outcome));
    }
    outcome
}
