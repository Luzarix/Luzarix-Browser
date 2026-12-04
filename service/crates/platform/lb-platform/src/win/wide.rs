//! UTF-16 strings for Win32 calls.

/// `text` as a NUL-terminated UTF-16 string.
pub(crate) fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// A NUL-terminated UTF-16 string as Rust text.
///
/// # Safety
/// `text` must point to a NUL-terminated UTF-16 string.
pub(crate) unsafe fn from_wide(text: *const u16) -> String {
    let mut len = 0;
    // SAFETY: the caller guarantees a terminating NUL within the allocation.
    while unsafe { *text.add(len) } != 0 {
        len += 1;
    }
    // SAFETY: `len` characters before the NUL are readable.
    String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(text, len) })
}
