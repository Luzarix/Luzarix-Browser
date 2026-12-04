//! Ed25519 signatures of JSON documents: the signed bytes are the document without its `signature` member in
//! canonical JSON ([`canonical`]), the same bytes the Python release tools sign (`engine/build/signing.py`).
//!
//! Verification is strict (RFC 8032 with the checks of `verify_strict`: no small-order keys, canonical `S`), and
//! the all-zero "unsigned" placeholder key is never a signer.

#![forbid(unsafe_code)]

pub mod canonical;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use ed25519_dalek::{Signer, SigningKey, VerifyingKey};
use serde_json::{Value, json};

/// A public key, 32 bytes.
pub type PublicKey = [u8; 32];

/// Why a signature is not accepted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignatureError {
    /// The document has no `signature` member or it is not `{algorithm, public_key, value}`.
    Missing,
    /// The key or the value is not valid base64 of the right length, or the algorithm is not `ed25519`.
    Malformed(String),
    /// The all-zero placeholder of unsigned development manifests.
    Unsigned,
    /// The signature does not match the document.
    Invalid,
    /// Valid, but made by a key that is not trusted here.
    Untrusted,
}

impl std::fmt::Display for SignatureError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Missing => write!(f, "the document is not signed"),
            Self::Malformed(what) => write!(f, "the signature is malformed: {what}"),
            Self::Unsigned => write!(f, "the document carries the unsigned placeholder"),
            Self::Invalid => write!(f, "the signature does not match the document"),
            Self::Untrusted => write!(f, "the document is signed by an unknown key"),
        }
    }
}

impl std::error::Error for SignatureError {}

fn decode<const N: usize>(text: Option<&str>, what: &str) -> Result<[u8; N], SignatureError> {
    let bytes = STANDARD
        .decode(text.ok_or(SignatureError::Missing)?)
        .map_err(|_| SignatureError::Malformed(format!("{what} is not base64")))?;
    bytes
        .try_into()
        .map_err(|_| SignatureError::Malformed(format!("{what} must be {N} bytes")))
}

/// Checks the signature of `document` with the key it names; returns that key.
pub fn verify(document: &Value) -> Result<PublicKey, SignatureError> {
    let signature = document.get("signature").ok_or(SignatureError::Missing)?;
    if signature.get("algorithm").and_then(Value::as_str) != Some("ed25519") {
        return Err(SignatureError::Malformed(
            "the algorithm must be ed25519".into(),
        ));
    }
    let public: PublicKey = decode(
        signature.get("public_key").and_then(Value::as_str),
        "public_key",
    )?;
    let value: [u8; 64] = decode(signature.get("value").and_then(Value::as_str), "value")?;
    if public == [0; 32] {
        return Err(SignatureError::Unsigned);
    }
    let key = VerifyingKey::from_bytes(&public).map_err(|_| SignatureError::Invalid)?;
    let signature = ed25519_dalek::Signature::from_bytes(&value);
    key.verify_strict(&canonical::signed_bytes(document), &signature)
        .map_err(|_| SignatureError::Invalid)?;
    Ok(public)
}

/// Checks the signature and that one of `trusted` made it.
pub fn verify_trusted(
    document: &Value,
    trusted: &[PublicKey],
) -> Result<PublicKey, SignatureError> {
    let key = verify(document)?;
    if trusted.contains(&key) {
        Ok(key)
    } else {
        Err(SignatureError::Untrusted)
    }
}

/// The public key of a 32-byte private seed.
pub fn public_key(seed: &[u8; 32]) -> PublicKey {
    SigningKey::from_bytes(seed).verifying_key().to_bytes()
}

/// `document` with a `signature` member made with the 32-byte private `seed`.
pub fn sign(document: &Value, seed: &[u8; 32]) -> Value {
    let key = SigningKey::from_bytes(seed);
    let value = key.sign(&canonical::signed_bytes(document));
    let mut signed = document.clone();
    if let Some(object) = signed.as_object_mut() {
        object.insert(
            "signature".into(),
            json!({
                "algorithm": "ed25519",
                "public_key": STANDARD.encode(key.verifying_key().to_bytes()),
                "value": STANDARD.encode(value.to_bytes()),
            }),
        );
    }
    signed
}
