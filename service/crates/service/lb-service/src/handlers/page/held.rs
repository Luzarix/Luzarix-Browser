//! Ends in the engines what a connection kept going, once the connection has ended.

use std::sync::Arc;

use lb_api::common::selectors::ProfileSelector;
use lb_api::events::network::NetworkRequest;
use lb_api::methods::frames::close::{FramesClose, FramesCloseParams};
use lb_api::methods::network::log_subscribe::{LogSubscribeParams, NetworkLogSubscribe};
use lb_rpc::Event;

use super::forward::call;
use crate::runtime::holdings::Holding;
use crate::service::Service;

/// From now on the holdings of a connection end with it.
pub(super) fn release_with_connection(service: &Arc<Service>) {
    let weak = Arc::downgrade(service);
    service.events.when_gone(move |connection| {
        if let Some(service) = weak.upgrade() {
            tokio::spawn(async move { release(&service, connection).await });
        }
    });
}

/// Ends everything `connection` holds. An engine that is gone, or a delivery that has ended, needs nothing more.
pub(super) async fn release(service: &Service, connection: u64) {
    for holding in service.holdings.take(connection) {
        match holding {
            Holding::Frames { profile, frames } => {
                let profile = ProfileSelector(profile);
                let _ = call::<FramesClose>(service, &FramesCloseParams { profile, frames }).await;
            }
            Holding::RequestLog { profile } => {
                if !service.events.gate_open(NetworkRequest::NAME, &profile) {
                    let off = LogSubscribeParams {
                        profile: ProfileSelector(profile),
                        enabled: false,
                        url_contains: None,
                    };
                    let _ = call::<NetworkLogSubscribe>(service, &off).await;
                }
            }
        }
    }
}
