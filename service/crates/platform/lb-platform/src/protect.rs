//! Data protection bound to the current user: DPAPI on Windows, the Keychain on macOS (not yet: Unsupported).
//! Used for `secrets.bin` (profile data keys, the transfer key, proxy passwords, tokens).

use std::io;

/// Protects `data` for the current user; `entropy` must be given again to unprotect.
pub fn protect(data: &[u8], entropy: &[u8]) -> io::Result<Vec<u8>> {
    sys::protect(data, entropy)
}

/// Unprotects data from [`protect`]; fails for another user, another entropy or changed bytes.
pub fn unprotect(data: &[u8], entropy: &[u8]) -> io::Result<Vec<u8>> {
    sys::unprotect(data, entropy)
}

#[cfg(windows)]
#[path = "protect/dpapi.rs"]
mod sys;

#[cfg(not(windows))]
mod sys {
    use std::io;

    fn unsupported() -> io::Error {
        io::Error::new(
            io::ErrorKind::Unsupported,
            "Keychain protection comes with the macOS stage",
        )
    }

    pub(super) fn protect(_: &[u8], _: &[u8]) -> io::Result<Vec<u8>> {
        Err(unsupported())
    }

    pub(super) fn unprotect(_: &[u8], _: &[u8]) -> io::Result<Vec<u8>> {
        Err(unsupported())
    }
}
