//! An HTTPS proxy: TLS to the proxy (rustls, the test identity of [`crate::identity`]), then HTTP CONNECT inside.

use std::sync::Arc;

use rustls::ServerConfig;
use tokio_rustls::TlsAcceptor;

use crate::http::serve_http;
use crate::identity::server_chain;
use crate::serve::listen;
use crate::{ProxyOptions, TestServer};

/// TLS of the test identity for a server that speaks `protocols` (none: says nothing of them).
pub(crate) fn acceptor(protocols: &[&str]) -> TlsAcceptor {
    let (certificates, key) = server_chain();
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let mut config = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .expect("protocol versions")
        .with_no_client_auth()
        .with_single_cert(certificates, key)
        .expect("server config");
    config.alpn_protocols = protocols.iter().map(|p| p.as_bytes().to_vec()).collect();
    TlsAcceptor::from(Arc::new(config))
}

/// An HTTPS proxy.
pub async fn https_proxy(options: ProxyOptions) -> TestServer {
    let options = Arc::new(options);
    let acceptor = acceptor(&[]);
    listen(move |stream, seen| {
        let options = options.clone();
        let acceptor = acceptor.clone();
        async move {
            let client = acceptor.accept(stream).await?;
            serve_http(client, &options, &seen).await
        }
    })
    .await
}
