//! rustls with the aws-lc provider, which has a key exchange that also holds against quantum computers (hybrid
//! X25519 + ML-KEM-768, for the clients that know it); certificates by rcgen.

use std::io;
use std::sync::Arc;

use rcgen::{
    CertificateParams, DnType, ExtendedKeyUsagePurpose, KeyPair, KeyUsagePurpose, date_time_ymd,
};
use rustls::ServerConfig;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use tokio::net::TcpStream;
use tokio_rustls::TlsAcceptor;

use super::TlsIdentity;
use crate::network::socket::Bytes;

/// The only name in the certificate.
const NAME: &str = "localhost";

pub(super) fn generate() -> io::Result<TlsIdentity> {
    let mut params = CertificateParams::new(vec![NAME.to_string()]).map_err(io::Error::other)?;
    params.distinguished_name.push(DnType::CommonName, NAME);
    params.key_usages = vec![KeyUsagePurpose::DigitalSignature];
    params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
    // Pinned, not renewed: it lives as long as the installation.
    params.not_before = date_time_ymd(2026, 1, 1);
    params.not_after = date_time_ymd(2056, 1, 1);
    let key = KeyPair::generate().map_err(io::Error::other)?;
    let certificate = params.self_signed(&key).map_err(io::Error::other)?;
    Ok(TlsIdentity {
        certificate: certificate.der().to_vec(),
        key: key.serialize_der(),
    })
}

/// Makes TLS connections of accepted ones (TLS 1.2 and 1.3).
#[derive(Clone)]
pub(crate) struct Acceptor(TlsAcceptor);

impl Acceptor {
    pub(crate) fn new(identity: &TlsIdentity) -> io::Result<Acceptor> {
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let chain = vec![CertificateDer::from(identity.certificate.clone())];
        let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(identity.key.clone()));
        let config = ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(io::Error::other)?
            .with_no_client_auth()
            .with_single_cert(chain, key)
            .map_err(io::Error::other)?;
        Ok(Acceptor(TlsAcceptor::from(Arc::new(config))))
    }

    pub(crate) async fn accept(&self, socket: TcpStream) -> io::Result<Box<dyn Bytes>> {
        Ok(Box::new(self.0.accept(socket).await?))
    }
}
