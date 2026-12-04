//! The TLS identity of the test servers, made in memory once per test process (no key is ever stored): a test root
//! that clients trust and a server certificate for `localhost` / `127.0.0.1` signed by it.

use std::sync::OnceLock;

use rcgen::{
    BasicConstraints, CertificateParams, CertifiedIssuer, DnType, ExtendedKeyUsagePurpose, IsCa,
    KeyPair, KeyUsagePurpose,
};
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};

/// The test servers' certificates and key (PEM).
#[derive(Debug)]
pub struct Identity {
    /// The root clients trust.
    pub root: String,
    /// The servers' certificate, signed by the root.
    pub server: String,
    /// The servers' private key.
    pub key: String,
}

/// This process's identity.
pub fn identity() -> &'static Identity {
    static MADE: OnceLock<Identity> = OnceLock::new();
    MADE.get_or_init(|| {
        let mut root = CertificateParams::new(Vec::<String>::new()).expect("root");
        root.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        root.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
        root.distinguished_name
            .push(DnType::CommonName, "Luzarix test root");
        let root = CertifiedIssuer::self_signed(root, KeyPair::generate().expect("root key"))
            .expect("root certificate");
        let names = vec!["localhost".to_string(), "127.0.0.1".to_string()];
        let mut server = CertificateParams::new(names).expect("names");
        server.key_usages = vec![KeyUsagePurpose::DigitalSignature];
        server.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
        let key = KeyPair::generate().expect("key");
        let signed = server.signed_by(&key, &root).expect("server certificate");
        Identity {
            root: root.pem(),
            server: signed.pem(),
            key: key.serialize_pem(),
        }
    })
}

/// The root, for clients to trust (PEM).
pub fn root_pem() -> Vec<u8> {
    identity().root.as_bytes().to_vec()
}

/// The root as DER.
pub fn root_der() -> CertificateDer<'static> {
    CertificateDer::from_pem_slice(identity().root.as_bytes()).expect("root")
}

/// The servers' certificate chain and key.
pub fn server_chain() -> (Vec<CertificateDer<'static>>, PrivateKeyDer<'static>) {
    let chain = CertificateDer::pem_slice_iter(identity().server.as_bytes())
        .collect::<Result<_, _>>()
        .expect("server certificate");
    let key = PrivateKeyDer::from_pem_slice(identity().key.as_bytes()).expect("key");
    (chain, key)
}
