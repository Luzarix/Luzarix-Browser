//! Extension ids: 16 bytes of the SHA-256 of a public key, written with the letters `a`–`p`, as in Chrome.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use lb_profile_schema::ProfileId;
use lb_profile_schema::start::ExtensionId;
use sha2::{Digest, Sha256};

/// Head of a 2048-bit RSA key: `SubjectPublicKeyInfo` up to the modulus.
const RSA_HEAD: [u8; 33] = [
    0x30, 0x82, 0x01, 0x22, 0x30, 0x0d, 0x06, 0x09, 0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01,
    0x01, 0x05, 0x00, 0x03, 0x82, 0x01, 0x0f, 0x00, 0x30, 0x82, 0x01, 0x0a, 0x02, 0x82, 0x01, 0x01,
    0x00,
];

/// The public exponent 65537.
const RSA_TAIL: [u8; 5] = [0x02, 0x03, 0x01, 0x00, 0x01];

/// The id of a public key.
pub fn id_of(key: &[u8]) -> ExtensionId {
    id_from_hash(&Sha256::digest(key))
}

/// The id with these first 16 bytes.
pub(crate) fn id_from_hash(hash: &[u8]) -> ExtensionId {
    let letter = |half: u8| char::from(b'a' + half);
    ExtensionId(
        hash.iter()
            .take(16)
            .flat_map(|byte| [letter(byte >> 4), letter(byte & 15)])
            .collect(),
    )
}

/// Whether `id` has the form of an id.
pub fn is_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| (b'a'..=b'p').contains(&b))
}

/// The key of a package without one, for one profile: it has the form of an RSA key nobody has the private half of.
/// The same profile and name give the same key, so an installation of the next version is an update.
pub fn own_key(profile: &ProfileId, name: &str) -> Vec<u8> {
    let mut modulus: Vec<u8> = (0u8..8)
        .flat_map(|block| {
            let mut hash = Sha256::new();
            hash.update(b"extension key 1\0");
            hash.update(profile.0.as_bytes());
            hash.update(name.as_bytes());
            hash.update([0, block]);
            hash.finalize().to_vec()
        })
        .collect();
    if let Some(first) = modulus.first_mut() {
        *first |= 0x80;
    }
    if let Some(last) = modulus.last_mut() {
        *last |= 1;
    }
    [RSA_HEAD.as_slice(), &modulus, &RSA_TAIL].concat()
}

/// A key as Chrome keeps it in a manifest.
pub fn key_text(key: &[u8]) -> String {
    STANDARD.encode(key)
}

/// The key a manifest carries: base64, with or without PEM lines; None when it is neither.
pub fn key_from_text(text: &str) -> Option<Vec<u8>> {
    let body: String = text
        .split("-----")
        .filter(|part| !part.starts_with("BEGIN ") && !part.starts_with("END "))
        .flat_map(str::chars)
        .filter(|c| !c.is_whitespace())
        .collect();
    STANDARD.decode(body).ok().filter(|key| !key.is_empty())
}

#[cfg(test)]
mod tests {
    use rsa::pkcs1v15::VerifyingKey;
    use rsa::pkcs8::DecodePublicKey;

    use super::*;

    fn profile(last: u8) -> ProfileId {
        let mut bytes = [7u8; 16];
        bytes[15] = last;
        ProfileId(uuid::Uuid::from_bytes(bytes))
    }

    #[test]
    fn an_id_is_the_hash_in_letters() {
        assert_eq!(
            id_from_hash(&[0x01, 0xef, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xff, 9]).0,
            format!("abop{}pp", "a".repeat(26))
        );
        assert!(is_id(&id_of(b"key").0));
        assert!(!is_id("abc") && !is_id(&"z".repeat(32)));
    }

    #[test]
    fn an_own_key_is_a_key_and_belongs_to_the_profile_and_name() {
        let key = own_key(&profile(1), "Notes");
        assert_eq!(key.len(), 294);
        assert!(VerifyingKey::<Sha256>::from_public_key_der(&key).is_ok());
        assert_eq!(key, own_key(&profile(1), "Notes"));
        assert_ne!(id_of(&key), id_of(&own_key(&profile(2), "Notes")));
        assert_ne!(id_of(&key), id_of(&own_key(&profile(1), "Other")));
    }

    #[test]
    fn manifest_keys_are_read_with_and_without_pem_lines() {
        let text = key_text(b"some key bytes");
        assert_eq!(
            key_from_text(&text).as_deref(),
            Some(b"some key bytes".as_slice())
        );
        let pem = format!("-----BEGIN PUBLIC KEY-----\n{text}\n-----END PUBLIC KEY-----");
        assert_eq!(
            key_from_text(&pem).as_deref(),
            Some(b"some key bytes".as_slice())
        );
        assert_eq!(key_from_text("not base64!"), None);
        assert_eq!(key_from_text(""), None);
    }
}
