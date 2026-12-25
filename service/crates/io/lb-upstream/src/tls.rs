//! TLS to HTTPS proxies through the operating system's TLS (SChannel on Windows, Secure Transport on macOS): the
//! system's trusted roots plus the user's own (a proxy behind a private certificate authority).

use native_tls::{Certificate, Protocol};
use tokio_native_tls::TlsConnector;

use crate::error::{UpstreamError, UpstreamResult};

/// A TLS connector trusting the system roots and `extra_roots` (PEM certificates).
pub fn connector(extra_roots: &[Vec<u8>]) -> UpstreamResult<TlsConnector> {
    speaking(&[], extra_roots)
}

/// The same for a server that must speak HTTP/2.
pub fn http2_connector(extra_roots: &[Vec<u8>]) -> UpstreamResult<TlsConnector> {
    speaking(&["h2"], extra_roots)
}

fn speaking(protocols: &[&str], extra_roots: &[Vec<u8>]) -> UpstreamResult<TlsConnector> {
    let mut builder = native_tls::TlsConnector::builder();
    if !protocols.is_empty() {
        builder.request_alpns(protocols);
    }
    builder.min_protocol_version(Some(Protocol::Tlsv12));
    for pem in extra_roots {
        let root = Certificate::from_pem(pem)
            .map_err(|e| UpstreamError::Tls(format!("a trusted root: {e}")))?;
        builder.add_root_certificate(root);
    }
    let connector = builder
        .build()
        .map_err(|e| UpstreamError::Tls(e.to_string()))?;
    Ok(TlsConnector::from(connector))
}
