//! The exit IP of a route: several "what is my IP" services asked through the route's own upstream at once; the
//! address most of them report wins (IPv4 and IPv6 separately). One wrong or silent service changes nothing. For a route
//! whose exit is known, the first service that names it settles the question ([`look`]).

use std::collections::BTreeMap;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use lb_upstream::Upstream;
use tokio::task::JoinSet;
use tokio_native_tls::TlsConnector;

use crate::asking;
use crate::error::{GeoError, GeoResult};

/// The services asked when the settings name none (plain-text answers).
pub const DEFAULT_SERVICES: &[&str] = &[
    "https://api.ipify.org/",
    "https://checkip.amazonaws.com/",
    "https://icanhazip.com/",
    "https://ifconfig.me/ip",
];

/// Tells its caller's address and is reached by an IPv6 address alone, as the engine reaches a site: the public resolver
/// of Cloudflare.
pub const IPV6_SERVICE: &str = "https://[2606:4700:4700::1111]/cdn-cgi/trace";

/// The exit addresses found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExitIps {
    /// The winning address of each family (IPv4 first).
    pub ips: Vec<IpAddr>,
    /// Services that answered with an address.
    pub answered: usize,
    /// Services asked.
    pub asked: usize,
}

/// What a look at a route whose exit is known found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// It leaves from a known address.
    Same,
    /// It leaves from another one.
    Other,
    /// No service answered.
    Silent,
}

/// Whether `upstream` still leaves from one of the `known` addresses; as quick as the quickest service when it does.
pub async fn look(
    upstream: Arc<dyn Upstream>,
    services: &[String],
    known: &[IpAddr],
    limit: Duration,
) -> GeoResult<Look> {
    let mut asking = ask_all(&upstream, services, &[], limit)?;
    let mut found = Look::Silent;
    while let Some(done) = asking.join_next().await {
        match done {
            Ok(Some(ip)) if known.contains(&ip) => return Ok(Look::Same),
            Ok(Some(_)) => found = Look::Other,
            _ => {}
        }
    }
    Ok(found)
}

/// Asks `services` through `upstream` (each within `limit`); HTTPS services through the system TLS with
/// `extra_roots` trusted too.
pub async fn exit_ips(
    upstream: Arc<dyn Upstream>,
    services: &[String],
    extra_roots: &[Vec<u8>],
    limit: Duration,
) -> GeoResult<ExitIps> {
    let mut asking = ask_all(&upstream, services, extra_roots, limit)?;
    let mut answers = Vec::new();
    while let Some(done) = asking.join_next().await {
        if let Ok(Some(ip)) = done {
            answers.push(ip);
        }
    }
    let ips: Vec<IpAddr> = [majority(&answers, true), majority(&answers, false)]
        .into_iter()
        .flatten()
        .collect();
    if ips.is_empty() {
        return Err(GeoError::NoExit(format!(
            "none of {} services answered",
            services.len()
        )));
    }
    Ok(ExitIps {
        ips,
        answered: answers.len(),
        asked: services.len(),
    })
}

/// The IPv6 address connections through `upstream` leave from, as `service` ([`IPV6_SERVICE`]) sees it; `None` when it
/// opens none to an IPv6 address.
pub async fn exit_ipv6(
    upstream: Arc<dyn Upstream>,
    service: &str,
    extra_roots: &[Vec<u8>],
    limit: Duration,
) -> Option<IpAddr> {
    let services = [service.to_string()];
    let mut asking = ask_all(&upstream, &services, extra_roots, limit).ok()?;
    let answer = asking.join_next().await?.ok()??;
    answer.is_ipv6().then_some(answer)
}

/// Every service at once; dropping the set ends the questions still open.
fn ask_all(
    upstream: &Arc<dyn Upstream>,
    services: &[String],
    extra_roots: &[Vec<u8>],
    limit: Duration,
) -> GeoResult<JoinSet<Option<IpAddr>>> {
    let tls =
        lb_upstream::tls::connector(extra_roots).map_err(|e| GeoError::NoExit(e.to_string()))?;
    let mut asking = JoinSet::new();
    for url in services {
        let (upstream, tls, url) = (upstream.clone(), tls.clone(), url.clone());
        asking.spawn(async move {
            let asked = ask(upstream.as_ref(), &tls, &url);
            tokio::time::timeout(limit, asked).await.ok().flatten()
        });
    }
    Ok(asking)
}

/// The address of one family reported most often (the first reported among equals).
fn majority(answers: &[IpAddr], v4: bool) -> Option<IpAddr> {
    let mut votes: BTreeMap<IpAddr, (usize, usize)> = BTreeMap::new();
    for (order, ip) in answers
        .iter()
        .enumerate()
        .filter(|(_, ip)| ip.is_ipv4() == v4)
    {
        votes.entry(*ip).or_insert((0, order)).0 += 1;
    }
    votes
        .into_iter()
        .max_by(|(_, (a, first_a)), (_, (b, first_b))| a.cmp(b).then(first_b.cmp(first_a)))
        .map(|(ip, _)| ip)
}

/// One service's answer: the address it starts with, or that of its line `ip=` (Cloudflare's `/cdn-cgi/trace`).
async fn ask(upstream: &dyn Upstream, tls: &TlsConnector, url: &str) -> Option<IpAddr> {
    let answer = asking::get(upstream, tls, url).await?;
    let first = answer.split_whitespace().next()?.parse().ok();
    first.or_else(|| {
        let mut lines = answer.lines();
        lines.find_map(|line| line.strip_prefix("ip=")?.trim().parse().ok())
    })
}
