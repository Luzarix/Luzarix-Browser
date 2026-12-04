//! An HTTPS proxy: TLS to the proxy (rustls), then HTTP CONNECT inside. Its certificate (`localhost`,
//! `127.0.0.1`) is made in memory once per test process; no key is ever stored.

use std::sync::{Arc, OnceLock};

use rcgen::{
    BasicConstraints, CertificateParams, ExtendedKeyUsagePurpose, IsCa, KeyPair, KeyUsagePurpose,
};
use rustls::ServerConfig;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use tokio_rustls::TlsAcceptor;

use crate::http::serve_http;
use crate::serve::listen;
use crate::{ProxyOptions, TestServer};

/// The certificate and key of this process's test proxies (PEM).
fn identity() -> &'static (String, String) {
    static MADE: OnceLock<(String, String)> = OnceLock::new();
    MADE.get_or_init(|| {
        let names = vec!["localhost".to_string(), "127.0.0.1".to_string()];
        let mut params = CertificateParams::new(names).expect("names");
        params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        params.key_usages = vec![
            KeyUsagePurpose::DigitalSignature,
            KeyUsagePurpose::KeyCertSign,
        ];
        params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
        let key = KeyPair::generate().expect("key");
        let certificate = params.self_signed(&key).expect("certificate");
        (certificate.pem(), key.serialize_pem())
    })
}

/// The test proxies' certificate, for clients to trust.
pub fn root_pem() -> Vec<u8> {
    identity().0.as_bytes().to_vec()
}

// The ring provider is deprecated for lacking post-quantum key exchange; a loopback test server needs none.
#[allow(deprecated)]
fn acceptor() -> TlsAcceptor {
    let (certificate, key) = identity();
    let certificates: Vec<CertificateDer<'static>> =
        CertificateDer::pem_slice_iter(certificate.as_bytes())
            .collect::<Result<_, _>>()
            .expect("certificate");
    let key = PrivateKeyDer::from_pem_slice(key.as_bytes()).expect("key");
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
