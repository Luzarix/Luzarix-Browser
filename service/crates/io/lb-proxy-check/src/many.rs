//! Many proxies at once, never more than `parallel` checks in flight.

use std::sync::Arc;

use lb_api::methods::proxies::info::{ProxyCheck, ProxyProtocol};
use lb_upstream::Upstream;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use crate::check::{Setup, check};

/// One proxy to check, under the caller's key.
pub type Job<K> = (K, Arc<dyn Upstream>, ProxyProtocol);

/// Checks every job, at most `parallel` at a time; results in completion order.
pub async fn check_many<K: Send + 'static>(
    jobs: Vec<Job<K>>,
    setup: Arc<Setup>,
    parallel: usize,
) -> Vec<(K, ProxyCheck)> {
    let gate = Arc::new(Semaphore::new(parallel.max(1)));
    let mut running = JoinSet::new();
    for (key, upstream, protocol) in jobs {
        let (gate, setup) = (gate.clone(), setup.clone());
        running.spawn(async move {
            let _turn = gate.acquire_owned().await;
            (key, check(upstream, protocol, &setup).await)
        });
    }
    let mut done = Vec::new();
    while let Some(finished) = running.join_next().await {
        if let Ok(result) = finished {
            done.push(result);
        }
    }
    done
}
