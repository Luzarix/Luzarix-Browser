//! Limits of a transfer file from someone else's hands (`docs/reference/transfer.md`, "Safety checks on import").

/// Most profiles in one file.
pub const MAX_PROFILES: usize = 1000;

/// Most entries in one file.
pub const MAX_ENTRIES: usize = 200_000;

/// Most bytes all entries unpack to.
pub const MAX_UNPACKED: u64 = 64 << 30;

/// Most bytes of one entry.
pub const MAX_ENTRY: u64 = 8 << 30;

/// Most bytes the content may have per byte of the file (decompression bombs), plus [`RATIO_ALLOWANCE`].
pub const MAX_RATIO: u64 = 200;

/// Bytes allowed beyond the ratio, so that tiny files are not refused.
pub const RATIO_ALLOWANCE: u64 = 1 << 20;

/// Largest manifest.
pub const MAX_MANIFEST: u64 = 64 << 20;

/// Largest `profile.json`, `state.json`, `proxy.json` or `gpu-set.json`.
pub const MAX_DOCUMENT: u64 = 4 << 20;

/// Most bytes `content` may unpack to for a file of `file_size` bytes.
pub fn ratio_limit(file_size: u64) -> u64 {
    file_size
        .saturating_mul(MAX_RATIO)
        .saturating_add(RATIO_ALLOWANCE)
        .min(MAX_UNPACKED)
}
