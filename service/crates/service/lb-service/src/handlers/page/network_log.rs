//! `network.log.subscribe` and `network.rules.set`. The request log is per connection: `network.request` is a gated
//! event, and a connection that turns the log on for a profile opens its gate for that profile (with its URL filter).
//! The engine logs a profile's requests while any connection wants them; a connection that ends wants them no more
//! ([`super::held`]).

use std::sync::Arc;

use lb_api::common::selectors::ProfileSelector;
use lb_api::events::network::NetworkRequest;
use lb_api::methods::network::log_subscribe::{LogSubscribeParams, NetworkLogSubscribe};
use lb_api::methods::network::rules_set::NetworkRulesSet;
use lb_rpc::{Empty, Event};
use lb_server::{Gate, MethodTable};
use serde_json::Value;

use super::forward::{call, forward};
use crate::errors::{ApiResult, from_store};
use crate::runtime::holdings::Holding;
use crate::service::Service;

pub(super) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    service.events.gate_event(NetworkRequest::NAME);
    forward::<NetworkRulesSet>(table, service);
    let service = service.clone();
    table.register::<NetworkLogSubscribe, _, _>(move |context, params| {
        let service = service.clone();
        async move {
            let connection = context.connection;
            let done = subscribe(&service, connection, params).await;
            // The client may have gone meanwhile.
            if !service.events.connected(connection) {
                service.events.unsubscribe(connection);
            }
            done
        }
    });
}

/// Opens or closes this connection's gate for the profile, then tells the engine whether anyone still listens.
async fn subscribe(
    service: &Service,
    connection: u64,
    params: LogSubscribeParams,
) -> ApiResult<Empty> {
    let id = service
        .profiles
        .resolve(&params.profile.0)
        .map_err(from_store)?;
    let key = id.0.to_string();
    let gate = params.enabled.then(|| {
        let profile = key.clone();
        let contains = params.url_contains.clone();
        Arc::new(move |event: &Value| {
            event["profile"] == profile.as_str()
                && contains
                    .as_deref()
                    .is_none_or(|text| event["url"].as_str().is_some_and(|url| url.contains(text)))
        }) as Gate
    });
    service
        .events
        .set_gate(NetworkRequest::NAME, connection, &key, gate);
    let profile = key.clone();
    service
        .holdings
        .add(connection, Holding::RequestLog { profile });
    let engine = LogSubscribeParams {
        profile: ProfileSelector(key.clone()),
        enabled: service.events.gate_open(NetworkRequest::NAME, &key),
        url_contains: None,
    };
    match call::<NetworkLogSubscribe>(service, &engine).await {
        Ok(done) => Ok(done),
        // Turning the log off succeeds even when the engine is gone; turning it on does not leave a gate open.
        Err(_) if !params.enabled => Ok(Empty {}),
        Err(problem) => {
            service
                .events
                .set_gate(NetworkRequest::NAME, connection, &key, None);
            Err(problem)
        }
    }
}
