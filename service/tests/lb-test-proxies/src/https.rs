//! An HTTPS proxy: TLS to the proxy (rustls with the `localhost` test certificate), then HTTP CONNECT inside.

use std::sync::Arc;

use rustls::ServerConfig;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use tokio_rustls::TlsAcceptor;

use crate::http::serve_http;
use crate::serve::listen;
use crate::{ProxyOptions, ROOT_PEM, TestServer};

const KEY_PEM: &[u8] = include_bytes!("../certs/localhost.key.pem");

// The ring provider is deprecated for lacking post-quantum key exchange; a loopback test server needs none.
#[allow(deprecated)]
fn acceptor() -> TlsAcceptor {
    let certificates: Vec<CertificateDer<'static>> = CertificateDer::pem_slice_iter(ROOT_PEM)
        .collect::<Result<_, _>>()
        .expect("certificate");
    let key = PrivateKeyDer::from_pem_slice(KEY_PEM).expect("key");
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .expect("protocol versions")
        .with_no_client_auth()
        .with_single_cert(certificates, key)
        .expect("server config");
    TlsAcceptor::from(Arc::new(config))
}

/// An HTTPS proxy.
pub async fn https_proxy(options: ProxyOptions) -> TestServer {
    let options = Arc::new(options);
    let acceptor = acceptor();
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
