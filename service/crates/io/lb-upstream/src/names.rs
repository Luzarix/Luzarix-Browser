//! Host names → addresses. Through a proxy the target's name is never resolved here (it travels to the proxy); a
//! resolver is asked only for the proxy server's own name, for targets in direct mode and for SOCKS4, which carries
//! no names. Which resolver serves profile traffic is the gateway's policy (DNS over HTTPS in direct mode).

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::future::Future;
use std::net::IpAddr;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex, PoisonError};

use crate::error::{UpstreamError, UpstreamResult};

/// A lookup being made.
pub type Resolving<'a> = Pin<Box<dyn Future<Output = UpstreamResult<Vec<IpAddr>>> + Send + 'a>>;

/// A resolver.
pub trait Resolve: Send + Sync + fmt::Debug {
    /// The addresses of `host` (never empty on success).
    fn resolve<'a>(&'a self, host: &'a str) -> Resolving<'a>;
}

/// Lookups made by [`SystemNames`] in this process.
static SYSTEM_LOOKUPS: AtomicU64 = AtomicU64::new(0);
/// The last good answers of [`SystemNames`].
static FOUND: LazyLock<Mutex<HashMap<String, Vec<IpAddr>>>> = LazyLock::new(Mutex::default);

/// `now`, or what was found for `host` before when the lookup failed: every connection of every profile behind a proxy
/// needs the address of its server, and one unanswered question to the system would break them all.
fn or_as_before(
    found: &Mutex<HashMap<String, Vec<IpAddr>>>,
    host: &str,
    now: UpstreamResult<Vec<IpAddr>>,
) -> UpstreamResult<Vec<IpAddr>> {
    let mut found = found.lock().unwrap_or_else(PoisonError::into_inner);
    match now {
        Ok(addresses) => {
            found.insert(host.to_string(), addresses.clone());
            Ok(addresses)
        }
        Err(error) => found.get(host).cloned().ok_or(error),
    }
}

/// The operating system's resolver (for proxy servers' names; never for targets).
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemNames;

impl SystemNames {
    /// How many lookups the system resolver was asked for by this process.
    pub fn lookups() -> u64 {
        SYSTEM_LOOKUPS.load(Ordering::Relaxed)
    }
}

impl Resolve for SystemNames {
    fn resolve<'a>(&'a self, host: &'a str) -> Resolving<'a> {
        SYSTEM_LOOKUPS.fetch_add(1, Ordering::Relaxed);
        Box::pin(async move {
            let found = tokio::net::lookup_host((host, 0))
                .await
                .map_err(|e| UpstreamError::Resolve(format!("{host}: {e}")))
                .and_then(|found| non_empty(host, found.map(|a| a.ip()).collect()));
            or_as_before(&FOUND, host, found)
        })
    }
}

/// A resolver that resolves nothing: the default for targets, which only a resolver the caller chose may resolve.
#[derive(Debug, Default, Clone, Copy)]
pub struct Unresolvable;

impl Resolve for Unresolvable {
    fn resolve<'a>(&'a self, host: &'a str) -> Resolving<'a> {
        Box::pin(async move {
            Err(UpstreamError::Resolve(format!(
                "{host}: no resolver is configured for target names"
            )))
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

#[cfg(test)]
mod tests {
    use std::net::Ipv4Addr;

    use super::*;

    #[test]
    fn a_failed_lookup_leaves_the_address_found_before() {
        let found = Mutex::default();
        let (one, other) = ([1, 2].map(|n| vec![IpAddr::V4(Ipv4Addr::new(203, 0, 113, n))])).into();
        let failed = || Err(UpstreamError::Resolve("no answer".into()));
        assert!(or_as_before(&found, "proxy.test", failed()).is_err());
        for now in [&one, &other] {
            let answer = or_as_before(&found, "proxy.test", Ok(Vec::clone(now)));
            assert_eq!(&answer.expect("found"), now);
            let answer = or_as_before(&found, "proxy.test", failed());
            assert_eq!(&answer.expect("found before"), now);
        }
        assert!(or_as_before(&found, "else.test", failed()).is_err());
    }
}
