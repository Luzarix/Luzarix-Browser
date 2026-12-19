//! The zip archive inside a CRX3 package: `Cr24`, format version 3, the length of the signed header, the header, then
//! the zip. The package's integrity comes from the SHA-256 the update server names for it (`omaha`).

use crate::error::{UpdateError, UpdateProblem};

const MAGIC: &[u8; 4] = b"Cr24";
const VERSION: u32 = 3;

fn broken(message: &str) -> UpdateError {
    UpdateError::new(
        UpdateProblem::Archive,
        format!("the Widevine package {message}"),
    )
}

/// The zip bytes of a CRX3 package.
pub(super) fn zip_of(package: &[u8]) -> Result<&[u8], UpdateError> {
    let word = |at: usize| -> Option<u32> {
        let bytes = package.get(at..at + 4)?;
        Some(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    };
    if package.get(..4) != Some(MAGIC.as_slice()) {
        return Err(broken("is not a CRX file"));
    }
    if word(4) != Some(VERSION) {
        return Err(broken("is not in the CRX3 format"));
    }
    let header = word(8).ok_or_else(|| broken("is cut short"))? as usize;
    package
        .get(12 + header..)
        .filter(|zip| zip.starts_with(b"PK"))
        .ok_or_else(|| broken("has no zip after its header"))
}

#[cfg(test)]
pub(super) fn package_of(zip: &[u8]) -> Vec<u8> {
    let header = [7u8; 5];
    let mut package = MAGIC.to_vec();
    package.extend_from_slice(&VERSION.to_le_bytes());
    package.extend_from_slice(&(header.len() as u32).to_le_bytes());
    package.extend_from_slice(&header);
    package.extend_from_slice(zip);
    package
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_zip_follows_the_header() {
        let package = package_of(b"PK\x03\x04rest");
        assert_eq!(zip_of(&package).ok(), Some(b"PK\x03\x04rest".as_slice()));
    }

    #[test]
    fn other_files_are_refused() {
        assert!(zip_of(b"PK\x03\x04").is_err());
        let mut crx2 = package_of(b"PK");
        crx2[4] = 2;
        assert!(zip_of(&crx2).is_err());
        let mut cut = package_of(b"PK");
        cut[8] = 200;
        assert!(zip_of(&cut).is_err());
        assert!(zip_of(b"Cr24\x03\x00").is_err());
    }
}
