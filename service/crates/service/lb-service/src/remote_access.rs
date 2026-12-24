//! Access to the API over the network, as the settings say: opens and closes the server's network listener, keeps its
//! token and its certificate in the secrets of the service. Off by default; what a client of it may do is the
//! server's and `lb_api::local_only`'s matter.

mod identity;
mod rules;

use std::sync::atomic::{AtomicBool, Ordering};

use lb_api::ErrorKind;
use lb_api::methods::service::remote_access::{
    RemoteAccessError, RemoteAccessStatus, RemoteAccessToken, RemoteEndpoint,
};
use lb_api::session::ApiToken;
use lb_server::network::{AccessToken, is_loopback};
use lb_server::{Limits, NetworkAccess, NetworkSettings, Server};
use tokio::sync::Mutex;

use crate::errors::{ApiResult, error};
use crate::service::Service;

pub(crate) use rules::check;

/// Environment variable: TLS on a loopback address too (tests of TLS clients, without a port open to the network).
pub const TLS_ALWAYS: &str = "LB_REMOTE_TLS_ALWAYS";

/// The network listener of the service.
#[derive(Debug, Default)]
pub struct RemoteAccess {
    state: Mutex<State>,
    listening: AtomicBool,
}

impl RemoteAccess {
    /// Whether the service listens to the network now.
    pub fn listening(&self) -> bool {
        self.listening.load(Ordering::Relaxed)
    }
}

#[derive(Debug, Default)]
struct State {
    /// The server that takes the connections; set by [`open`].
    server: Option<Server>,
    open: Option<Open>,
    /// Why the listener could not be opened.
    problem: Option<RemoteAccessError>,
}

#[derive(Debug)]
struct Open {
    access: NetworkAccess,
    fingerprint: Option<String>,
}

/// Gives the service its server and listens to the network when the settings say so.
pub async fn open(service: &Service, server: Server) {
    service.remote_access.state.lock().await.server = Some(server);
    apply(service).await;
}

/// Disconnects the network clients and stops listening.
pub async fn close(service: &Service) {
    let mut state = service.remote_access.state.lock().await;
    state.server = None;
    stop(service, &mut state).await;
}

/// Makes the listener what the settings say. What goes wrong is told by [`status`].
pub(crate) async fn apply(service: &Service) {
    let mut state = service.remote_access.state.lock().await;
    stop(service, &mut state).await;
    state.problem = None;
    let Some(server) = state.server.clone() else {
        return;
    };
    if !service.settings().remote_access.enabled {
        return;
    }
    match listen(service, &server).await {
        Ok(open) => {
            tracing::info!(address = %open.access.address(), tls = open.fingerprint.is_some(), "listening to the network");
            state.open = Some(open);
            service
                .remote_access
                .listening
                .store(true, Ordering::Relaxed);
        }
        Err(problem) => {
            tracing::warn!(%problem, "not listening to the network");
            state.problem = Some(rules::explain(&problem));
        }
    }
}

async fn stop(service: &Service, state: &mut State) {
    service
        .remote_access
        .listening
        .store(false, Ordering::Relaxed);
    if let Some(open) = state.open.take() {
        open.access.close().await;
        tracing::info!("no longer listening to the network");
    }
}

async fn listen(service: &Service, server: &Server) -> std::io::Result<Open> {
    let settings = service.settings().remote_access;
    let address = rules::address(&settings);
    let token = identity::token(&service.secrets)?;
    let tls = match is_loopback(address) && std::env::var_os(TLS_ALWAYS).is_none() {
        true => None,
        false => Some(identity::certificate(&service.secrets)?),
    };
    let fingerprint = tls.as_ref().map(|tls| tls.fingerprint());
    let network = NetworkSettings {
        address: (address, settings.port.unwrap_or(0)).into(),
        token: AccessToken::new(token.expose()),
        tls,
        origins: settings.origins,
        host_names: lb_platform::host::names(),
        limits: Limits::default(),
    };
    let access = server.listen(network).await?;
    Ok(Open {
        access,
        fingerprint,
    })
}

/// `service.remote_access.status`.
pub(crate) async fn status(service: &Service) -> RemoteAccessStatus {
    let state = service.remote_access.state.lock().await;
    let open = state.open.as_ref();
    RemoteAccessStatus {
        enabled: service.settings().remote_access.enabled,
        listening: open.map(|open| RemoteEndpoint {
            address: open.access.address().ip(),
            port: open.access.address().port(),
            fingerprint: open.fingerprint.clone(),
        }),
        error: state.problem.clone(),
        clients: open.map_or(0, |open| open.access.clients() as u32),
    }
}

/// `service.remote_access.token`.
pub(crate) async fn token(service: &Service) -> ApiResult<RemoteAccessToken> {
    // The lock keeps two first calls from making two tokens.
    let _state = service.remote_access.state.lock().await;
    let token = identity::token(&service.secrets).map_err(unavailable)?;
    Ok(RemoteAccessToken {
        token: ApiToken(token.into_inner()),
    })
}

/// `service.remote_access.replace_token`.
pub(crate) async fn replace_token(service: &Service) -> ApiResult<RemoteAccessToken> {
    let state = service.remote_access.state.lock().await;
    let token = identity::make_token(&service.secrets).map_err(unavailable)?;
    if let Some(open) = &state.open {
        open.access.replace_token(AccessToken::new(token.expose()));
    }
    tracing::info!("the token of remote access was replaced");
    Ok(RemoteAccessToken {
        token: ApiToken(token.into_inner()),
    })
}

fn unavailable(problem: std::io::Error) -> lb_api::ErrorObject {
    error(ErrorKind::InternalError, "secrets unavailable").with_detail(problem.to_string())
}
