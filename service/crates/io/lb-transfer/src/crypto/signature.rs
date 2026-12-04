//! The sender's Ed25519 signature over the canonical manifest (`lb-signing`). Any valid signature is accepted; who
//! signed is shown to the user (a known or trusted contact, or an unknown sender).

use lb_formats::transfer_manifest::TransferManifest;
use serde_json::Value;

use crate::error::{TransferError, TransferResult};
use crate::identity::TransferIdentity;

/// The signed manifest as JSON bytes.
pub fn signed_bytes(
    manifest: &TransferManifest,
    identity: &TransferIdentity,
) -> TransferResult<Vec<u8>> {
    let value =
        serde_json::to_value(manifest).map_err(|e| TransferError::rejected(e.to_string()))?;
    let signed = identity.sign(&value);
    serde_json::to_vec_pretty(&signed).map_err(|e| TransferError::rejected(e.to_string()))
}

/// Checks the signature of manifest bytes and reads it; returns the manifest and the signer's public key.
pub fn verified(bytes: &[u8]) -> TransferResult<(TransferManifest, [u8; 32])> {
    let value: Value = serde_json::from_slice(bytes)
        .map_err(|e| TransferError::rejected(format!("the manifest is not JSON: {e}")))?;
    if value.get("format").and_then(Value::as_str) != Some("lbx/1") {
        return Err(TransferError::rejected(
            "the file is not lbx/1 (another major version or another format)",
        ));
    }
    let signer = lb_signing::verify(&value)
        .map_err(|e| TransferError::rejected(format!("the manifest signature is refused: {e}")))?;
    let manifest = serde_json::from_value(value)
        .map_err(|e| TransferError::rejected(format!("the manifest does not match lbx/1: {e}")))?;
    Ok((manifest, signer))
}
