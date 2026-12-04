//! Names over DNS over HTTPS (RFC 8484): `POST application/dns-message` to the configured server through the
//! system's TLS. The server is reached at its own fixed addresses, so the system resolver is never asked — not even
//! for the server's name. Answers are cached for their TTL, kept between 30 s and 10 min.

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use lb_api::methods::service::settings::DohServer;
use reqwest::header::{ACCEPT, CONTENT_TYPE};

use crate::dns_wire::{self, Answer, RecordType, WireError};
use crate::error::{UpstreamError, UpstreamResult};
use crate::names::{Resolve, Resolving};

const MEDIA: &str = "application/dns-message";
const SHORTEST: Duration = Duration::from_secs(30);
const LONGEST: Duration = Duration::from_secs(600);
const CACHED_NAMES: usize = 4096;

/// A DNS-over-HTTPS resolver.
#[derive(Debug)]
pub struct DohNames {
    client: reqwest::Client,
    url: reqwest::Url,
    cache: Mutex<HashMap<String, (Instant, Vec<IpAddr>)>>,
}

impl DohNames {
    /// A resolver asking `server`; `extra_roots` (PEM) are trusted besides the system's; `limit` bounds each query.
    pub fn new(
        server: &DohServer,
        extra_roots: &[Vec<u8>],
        limit: Duration,
    ) -> UpstreamResult<DohNames> {
        let bad = |why: String| {
            UpstreamError::Resolve(format!("DNS-over-HTTPS server {}: {why}", server.url))
        };
        let url = reqwest::Url::parse(&server.url).map_err(|e| bad(e.to_string()))?;
        let host = url
            .host_str()
            .ok_or_else(|| bad("no host".into()))?
            .to_string();
        if url.scheme() != "https" {
            return Err(bad("not https".into()));
        }
        let port = url.port_or_known_default().unwrap_or(443);
        let bare = host.trim_start_matches('[').trim_end_matches(']');
        if bare.parse::<IpAddr>().is_err() && server.addresses.is_empty() {
            return Err(bad(
                "its addresses are needed (its name is never resolved by the system)".into(),
            ));
        }
        let addresses: Vec<SocketAddr> = server
            .addresses
            .iter()
            .map(|ip| SocketAddr::new(*ip, port))
            .collect();
        let mut builder = reqwest::Client::builder()
            .no_proxy()
            .https_only(true)
            .timeout(limit)
            .resolve_to_addrs(&host, &addresses);
        for pem in extra_roots {
            let root = reqwest::Certificate::from_pem(pem).map_err(|e| bad(e.to_string()))?;
            builder = builder.add_root_certificate(root);
        }
        let client = builder.build().map_err(|e| bad(e.to_string()))?;
        Ok(DohNames {
            client,
            url,
            cache: Mutex::new(HashMap::new()),
        })
    }

    async fn lookup(&self, name: &str, kind: RecordType) -> UpstreamResult<Answer> {
        let failed = |why: String| UpstreamError::Resolve(format!("{name}: {why}"));
        let body = dns_wire::query(name, kind).map_err(|_| failed("not a host name".into()))?;
        let response = self
            .client
            .post(self.url.clone())
            .header(CONTENT_TYPE, MEDIA)
            .header(ACCEPT, MEDIA)
            .body(body)
            .send()
            .await
            .map_err(|e| failed(e.to_string()))?;
        if !response.status().is_success() {
            return Err(failed(format!(
                "the DNS server answered HTTP {}",
                response.status()
            )));
        }
        let bytes = response.bytes().await.map_err(|e| failed(e.to_string()))?;
        dns_wire::answer(&bytes, kind).map_err(|e| match e {
            WireError::Code(3) => failed("no such name".into()),
            other => failed(format!("{other:?}")),
        })
    }

    fn cached(&self, key: &str) -> Option<Vec<IpAddr>> {
        let cache = self.cache.lock().ok()?;
        let (until, addresses) = cache.get(key)?;
        (*until > Instant::now()).then(|| addresses.clone())
    }

    fn remember(&self, key: String, addresses: &[IpAddr], ttl: u32) {
        if let Ok(mut cache) = self.cache.lock() {
            if cache.len() >= CACHED_NAMES {
                cache.clear();
            }
            let keep = Duration::from_secs(u64::from(ttl)).clamp(SHORTEST, LONGEST);
            cache.insert(key, (Instant::now() + keep, addresses.to_vec()));
        }
    }
}

impl Resolve for DohNames {
    fn resolve<'a>(&'a self, host: &'a str) -> Resolving<'a> {
        Box::pin(async move {
            let key = host.trim_end_matches('.').to_ascii_lowercase();
            if let Some(addresses) = self.cached(&key) {
                return Ok(addresses);
            }
            let (v4, v6) = tokio::join!(
                self.lookup(host, RecordType::A),
                self.lookup(host, RecordType::Aaaa)
            );
            let mut found = Vec::new();
            let mut ttl = u32::MAX;
            for answer in [&v4, &v6].into_iter().flatten() {
                if !answer.addresses.is_empty() {
                    found.extend_from_slice(&answer.addresses);
                    ttl = ttl.min(answer.ttl);
                }
            }
            if found.is_empty() {
                return Err(v4
                    .err()
                    .unwrap_or_else(|| UpstreamError::Resolve(format!("{host}: no addresses"))));
            }
            self.remember(key, &found, ttl);
            Ok(found)
        })
    }
}
