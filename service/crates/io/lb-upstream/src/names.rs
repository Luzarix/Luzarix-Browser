//! Host names → addresses. Through a proxy the target's name is never resolved here (it travels to the proxy); a
//! resolver is asked only for the proxy server's own name, for targets in direct mode and for SOCKS4, which carries
//! no names. Which resolver serves profile traffic is the gateway's policy (DNS over HTTPS in direct mode).

use std::collections::BTreeMap;
use std::fmt;
use std::future::Future;
use std::net::IpAddr;
use std::pin::Pin;
use std::sync::Mutex;

use crate::error::{UpstreamError, UpstreamResult};

/// A lookup being made.
pub type Resolving<'a> = Pin<Box<dyn Future<Output = UpstreamResult<Vec<IpAddr>>> + Send + 'a>>;

/// A resolver.
pub trait Resolve: Send + Sync + fmt::Debug {
    /// The addresses of `host` (never empty on success).
    fn resolve<'a>(&'a self, host: &'a str) -> Resolving<'a>;
}

/// The operating system's resolver.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemNames;

impl Resolve for SystemNames {
    fn resolve<'a>(&'a self, host: &'a str) -> Resolving<'a> {
        Box::pin(async move {
            let found = tokio::net::lookup_host((host, 0))
                .await
                .map_err(|e| UpstreamError::Resolve(format!("{host}: {e}")))?;
            non_empty(host, found.map(|a| a.ip()).collect())
        })
    }
}

/// A fixed table of names that remembers every name it was asked for (tests, pinned addresses).
#[derive(Debug, Default)]
pub struct FixedNames {
    table: BTreeMap<String, Vec<IpAddr>>,
    asked: Mutex<Vec<String>>,
}

impl FixedNames {
    /// A table of `name → addresses`.
    pub fn of(entries: impl IntoIterator<Item = (String, Vec<IpAddr>)>) -> FixedNames {
        FixedNames {
            table: entries.into_iter().collect(),
            asked: Mutex::new(Vec::new()),
        }
    }

    /// Every name asked for, in order.
    pub fn asked(&self) -> Vec<String> {
        self.asked.lock().map(|a| a.clone()).unwrap_or_default()
    }
}

impl Resolve for FixedNames {
    fn resolve<'a>(&'a self, host: &'a str) -> Resolving<'a> {
        if let Ok(mut asked) = self.asked.lock() {
            asked.push(host.to_string());
        }
        let found = self
            .table
            .get(&host.to_ascii_lowercase())
            .cloned()
            .unwrap_or_default();
        Box::pin(async move { non_empty(host, found) })
    }
}

fn non_empty(host: &str, found: Vec<IpAddr>) -> UpstreamResult<Vec<IpAddr>> {
    if found.is_empty() {
        Err(UpstreamError::Resolve(format!("{host}: no addresses")))
    } else {
        Ok(found)
    }
}

/// The addresses of `host`: itself when it is an IP address (IPv6 with or without brackets), else resolved.
pub async fn addresses(names: &dyn Resolve, host: &str) -> UpstreamResult<Vec<IpAddr>> {
    let bare = host.trim_start_matches('[').trim_end_matches(']');
    match bare.parse::<IpAddr>() {
        Ok(ip) => Ok(vec![ip]),
        Err(_) => names.resolve(host).await,
    }
}
