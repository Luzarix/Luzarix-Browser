//! TLS of the network listener: a self-signed certificate of this installation. Clients pin its fingerprint, so it
//! needs no authority; it names nothing but `localhost`, so it tells a scanner nothing about the computer.
//!
//! rustls with aws-lc, whose C part builds with the Windows toolchain only until there are builds on macOS itself (the
//! macOS check of the workspace runs on Windows): elsewhere there is no TLS yet, and so no access beyond loopback.

#[cfg(windows)]
#[path = "with_rustls.rs"]
mod provider;
#[cfg(not(windows))]
#[path = "without_rustls.rs"]
mod provider;

use std::io;

use sha2::{Digest, Sha256};

pub(crate) use provider::Acceptor;

/// A certificate and its private key.
#[derive(Clone)]
pub struct TlsIdentity {
    /// The certificate, DER.
    pub certificate: Vec<u8>,
    /// Its private key, PKCS #8 DER.
    pub key: Vec<u8>,
}

impl std::fmt::Debug for TlsIdentity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("TlsIdentity")
            .field(&self.fingerprint())
            .finish()
    }
}

impl TlsIdentity {
    /// A new key and its self-signed certificate.
    pub fn generate() -> io::Result<TlsIdentity> {
        provider::generate()
    }

    /// Whether a listener can use it (a damaged one is replaced).
    pub fn usable(&self) -> bool {
        Acceptor::new(self).is_ok()
    }

    /// SHA-256 of the certificate as browsers and Node show it: `AB:CD:…`.
    pub fn fingerprint(&self) -> String {
        let digest = Sha256::digest(&self.certificate);
        let pairs: Vec<String> = digest.iter().map(|byte| format!("{byte:02X}")).collect();
        pairs.join(":")
    }
}
