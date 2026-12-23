//! The key inside a `SubjectPublicKeyInfo` (DER), as far as CRX files use it.

/// Object identifiers with their DER header.
const RSA: &[u8] = &[0x06, 9, 0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 1, 1, 1];
const EC: &[u8] = &[0x06, 7, 0x2a, 0x86, 0x48, 0xce, 0x3d, 2, 1];
const P256: &[u8] = &[0x06, 8, 0x2a, 0x86, 0x48, 0xce, 0x3d, 3, 1, 7];

/// A public key in the form the signature check takes.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum PublicKey<'a> {
    /// `RSAPublicKey` (PKCS #1).
    Rsa(&'a [u8]),
    /// Uncompressed point on P-256.
    P256(&'a [u8]),
}

/// Takes `info` apart; None for a damaged one or another algorithm.
pub(crate) fn public_key(info: &[u8]) -> Option<PublicKey<'_>> {
    let (outer, rest) = element(0x30, info)?;
    let (algorithm, after) = element(0x30, outer)?;
    let (bits, end) = element(0x03, after)?;
    let key = bits.strip_prefix(&[0])?;
    if !rest.is_empty() || !end.is_empty() {
        return None;
    }
    if algorithm.starts_with(RSA) {
        return Some(PublicKey::Rsa(key));
    }
    (algorithm.strip_prefix(EC) == Some(P256)).then_some(PublicKey::P256(key))
}

/// Content of the element with `tag` at the start of `bytes`, and what follows it.
fn element(tag: u8, bytes: &[u8]) -> Option<(&[u8], &[u8])> {
    let (&found, rest) = bytes.split_first()?;
    let (&first, rest) = rest.split_first()?;
    let (length, rest) = if first < 0x80 {
        (usize::from(first), rest)
    } else {
        let count = usize::from(first & 0x7f);
        let digits = rest.get(..count).filter(|_| (1..=4).contains(&count))?;
        let length = digits.iter().fold(0usize, |n, &d| n << 8 | usize::from(d));
        (length, &rest[count..])
    };
    (found == tag && rest.len() >= length).then(|| rest.split_at(length))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn other_or_damaged_keys_are_not_read() {
        assert_eq!(public_key(&[]), None);
        assert_eq!(public_key(&[0x30, 0x80]), None);
        assert_eq!(public_key(&[0x30, 0x84, 0xff, 0xff, 0xff, 0xff]), None);
        assert_eq!(public_key(&[0x30, 4, 0x30, 0, 0x03, 0]), None);
    }
}
