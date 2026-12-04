//! Signatures: made here and by the Python release tools, checked strictly.

use lb_signing::{SignatureError, public_key, sign, verify, verify_trusted};
use serde_json::{Value, json};

const SEED: [u8; 32] = [7; 32];

fn manifest() -> Value {
    json!({"format": "lbe/1", "version": "158.0.8127.107", "build": 1, "assets": [{"name": "a.zip", "size": 3}]})
}

#[test]
fn a_signed_document_verifies_with_its_key() {
    let signed = sign(&manifest(), &SEED);
    assert_eq!(verify(&signed), Ok(public_key(&SEED)));
    assert_eq!(
        verify_trusted(&signed, &[public_key(&SEED)]),
        Ok(public_key(&SEED))
    );
    assert_eq!(
        verify_trusted(&signed, &[public_key(&[8; 32])]),
        Err(SignatureError::Untrusted)
    );
}

#[test]
fn any_change_breaks_the_signature() {
    let mut signed = sign(&manifest(), &SEED);
    signed["assets"][0]["size"] = json!(4);
    assert_eq!(verify(&signed), Err(SignatureError::Invalid));
}

#[test]
fn the_unsigned_placeholder_is_refused() {
    let mut unsigned = manifest();
    unsigned["signature"] = json!({"algorithm": "ed25519", "public_key": "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
        "value": "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=="});
    assert_eq!(verify(&unsigned), Err(SignatureError::Unsigned));
    assert_eq!(verify(&manifest()), Err(SignatureError::Missing));
}

#[test]
fn a_manifest_signed_by_the_python_tools_verifies() {
    // Signed by `engine/build/signing.py` with the test seed bytes(range(32)) (a public test value).
    let text = include_str!("python-signed.json");
    let document: Value = serde_json::from_str(text).expect("json");
    let seed: [u8; 32] = std::array::from_fn(|i| i as u8);
    assert_eq!(verify(&document), Ok(public_key(&seed)));
}
