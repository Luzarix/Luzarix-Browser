//! The token a network client presents. The server keeps its SHA-256 only and compares digests in constant time.

use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

/// What the server knows of the token.
#[derive(Clone)]
pub struct AccessToken([u8; 32]);

impl std::fmt::Debug for AccessToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("AccessToken(..)")
    }
}

impl AccessToken {
    /// The token `text`.
    pub fn new(text: &str) -> AccessToken {
        AccessToken(Sha256::digest(text.as_bytes()).into())
    }

    /// Whether a client offers this token; the time taken says nothing about how much of it is right.
    pub(crate) fn matches(&self, offered: &str) -> bool {
        let offered: [u8; 32] = Sha256::digest(offered.as_bytes()).into();
        self.0.ct_eq(&offered).into()
    }
}
