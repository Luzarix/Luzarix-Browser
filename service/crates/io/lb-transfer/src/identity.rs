//! The transfer key of a manager: one random 32-byte Ed25519 seed (kept in `secrets.bin`). It signs manifests, and
//! its X25519 form receives files: the recipient code `lbr1…` is the Montgomery form of the Ed25519 public key, so a
//! file's signer can be matched to the recipient code of a contact.

use std::str::FromStr;

use bech32::{Bech32, Hrp};
use ed25519_dalek::{SigningKey, VerifyingKey};
use lb_diag::Secret;
use sha2::{Digest, Sha256};

use crate::error::{TransferError, TransferProblem, TransferResult};

/// Human-readable part of recipient codes.
pub const RECIPIENT_HRP: &str = "lbr";

/// The transfer key of this manager.
#[derive(Debug)]
pub struct TransferIdentity {
    seed: Secret<[u8; 32]>,
}

fn invalid(message: impl Into<String>) -> TransferError {
    TransferError::new(TransferProblem::Invalid, message)
}

fn bech32_text(hrp: &str, bytes: &[u8]) -> String {
    let hrp = Hrp::parse(hrp).unwrap_or(Hrp::parse_unchecked("lbr"));
    bech32::encode::<Bech32>(hrp, bytes).unwrap_or_default()
}

impl TransferIdentity {
    /// A new random key.
    pub fn generate() -> TransferResult<TransferIdentity> {
        let mut seed = [0u8; 32];
        getrandom::fill(&mut seed)
            .map_err(|e| TransferError::new(TransferProblem::Io, e.to_string()))?;
        Ok(TransferIdentity::from_seed(Secret::new(seed)))
    }

    /// The key of a stored seed.
    pub fn from_seed(seed: Secret<[u8; 32]>) -> TransferIdentity {
        TransferIdentity { seed }
    }

    /// The seed, for storing it.
    pub fn seed(&self) -> &Secret<[u8; 32]> {
        &self.seed
    }

    /// The Ed25519 public key (the signer of this manager's files).
    pub fn public_key(&self) -> [u8; 32] {
        lb_signing::public_key(self.seed.expose())
    }

    /// The recipient code others encrypt files to.
    pub fn recipient_code(&self) -> String {
        code_for_signer(&self.public_key()).unwrap_or_default()
    }

    /// Signs a manifest.
    pub fn sign(&self, document: &serde_json::Value) -> serde_json::Value {
        lb_signing::sign(document, self.seed.expose())
    }

    /// The age identity that opens files sent to [`TransferIdentity::recipient_code`].
    pub fn age_identity(&self) -> TransferResult<age::x25519::Identity> {
        let scalar = SigningKey::from_bytes(self.seed.expose()).to_scalar_bytes();
        let text = bech32_text("age-secret-key-", &scalar).to_uppercase();
        age::x25519::Identity::from_str(&text).map_err(|e| invalid(format!("transfer key: {e}")))
    }
}

/// The recipient code of a signer's Ed25519 public key.
pub fn code_for_signer(public_key: &[u8; 32]) -> TransferResult<String> {
    let key =
        VerifyingKey::from_bytes(public_key).map_err(|_| invalid("not an Ed25519 public key"))?;
    Ok(bech32_text(RECIPIENT_HRP, key.to_montgomery().as_bytes()))
}

/// The X25519 key of a recipient code.
pub fn recipient_key(code: &str) -> TransferResult<[u8; 32]> {
    let (hrp, bytes) =
        bech32::decode(code).map_err(|_| invalid(format!("{code:?} is not a recipient code")))?;
    if hrp.as_str() != RECIPIENT_HRP {
        return Err(invalid(format!("{code:?} is not a recipient code (lbr1…)")));
    }
    bytes
        .try_into()
        .map_err(|_| invalid(format!("{code:?} has the wrong length")))
}

/// The age recipient of a recipient code.
///
/// Classic X25519 (age v1, `lbx/1`): short codes to copy by hand. age 0.13 marks it as not safe against future
/// quantum computers; a post-quantum code would be a new recipient code version.
#[allow(deprecated)]
pub fn age_recipient(code: &str) -> TransferResult<age::x25519::Recipient> {
    let key = recipient_key(code)?;
    age::x25519::Recipient::from_str(&bech32_text("age", &key))
        .map_err(|e| invalid(format!("{code:?}: {e}")))
}

/// A short fingerprint of a signing key, for comparing by another channel: `1a2b-3c4d-5e6f-7081`.
pub fn fingerprint(public_key: &[u8; 32]) -> String {
    let digest = Sha256::digest(public_key);
    let hex: Vec<String> = digest[..8]
        .chunks(2)
        .map(|pair| format!("{:02x}{:02x}", pair[0], pair[1]))
        .collect();
    hex.join("-")
}

#[cfg(test)]
mod tests {
    use age::secrecy::ExposeSecret as _;

    use super::*;

    #[test]
    fn the_recipient_code_is_the_age_recipient_of_the_identity() {
        let identity = TransferIdentity::from_seed(Secret::new([5; 32]));
        let code = identity.recipient_code();
        assert!(code.starts_with("lbr1"), "{code}");
        let from_code = age_recipient(&code).expect("recipient").to_string();
        let from_identity = identity
            .age_identity()
            .expect("identity")
            .to_public()
            .to_string();
        assert_eq!(from_code, from_identity);
        assert!(
            !identity
                .age_identity()
                .expect("identity")
                .to_string()
                .expose_secret()
                .is_empty()
        );
        assert_eq!(fingerprint(&identity.public_key()).len(), 19);
    }

    #[test]
    fn foreign_codes_are_refused() {
        assert!(
            recipient_key("age1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq8x6c0")
                .is_err()
        );
        assert!(recipient_key("lbr1").is_err());
    }
}
