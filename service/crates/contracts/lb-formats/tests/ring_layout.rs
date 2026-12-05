//! The frame ring keeps the byte offsets of the emulator's `lfr/1` (one reader reads both), and the browser's extra
//! members stay inside bytes `lfr/1` leaves reserved.

use lb_formats::ring_layout::*;

/// Offsets of the `lfr/1` header and slot table, as `lfr/1` defines them.
const LFR1: [(&str, usize, usize); 17] = [
    ("magic", AT_MAGIC, 0),
    ("version", AT_VERSION, 4),
    ("header_size", AT_HEADER_SIZE, 8),
    ("slot_count", AT_SLOT_COUNT, 12),
    ("slot_size", AT_SLOT_SIZE, 16),
    ("slot_offset", AT_SLOT_OFFSET, 24),
    ("writer_pid", AT_WRITER_PID, 32),
    ("state", AT_STATE, 36),
    ("published", AT_PUBLISHED, 40),
    ("latest", AT_LATEST, 48),
    ("consumers", AT_CONSUMERS, 64),
    ("slots", AT_SLOTS, 128),
    ("slot.seq", SLOT_SEQ, 0),
    ("slot.frame", SLOT_FRAME, 8),
    ("slot.time_us", SLOT_TIME_US, 16),
    ("slot.width", SLOT_WIDTH, 24),
    ("slot.format", SLOT_FORMAT, 36),
];

#[test]
fn lfr1_offsets_are_unchanged() {
    for (name, ours, lfr1) in LFR1 {
        assert_eq!(ours, lfr1, "{name}");
    }
    assert_eq!(MAGIC.to_le_bytes(), *b"LFR1");
    assert_eq!((MAJOR, HEADER_SIZE, SLOT_ENTRY), (1, 4096, 64));
    assert_eq!(SLOT_HEIGHT, 28);
    assert_eq!(SLOT_STRIDE, 32);
}

#[test]
fn browser_members_are_minor_version_one() {
    // The placement of the members is checked at compile time in `ring_layout.rs`.
    assert_eq!(MINOR, 1);
    assert_eq!(FORMAT_XR24.to_le_bytes(), *b"XR24");
    assert_eq!((AT_META, META_ENTRY, USED_END), (512, 256, 1536));
}

/// Offsets of `lfr` 1.1 (the emulator's ADR 0017), which browser texture rings follow (ADR 0001).
#[test]
fn lfr11_texture_members_are_the_emulators() {
    assert_eq!((AT_FEATURES, FEATURE_TEXTURES), (52, 1));
    assert_eq!((AT_TEXTURE_BLOCK, TEXTURE_BLOCK), (384, 64));
    assert_eq!(
        (
            TEX_ADAPTER_LUID,
            TEX_DXGI_FORMAT,
            TEX_COUNT,
            TEX_WIDTH,
            TEX_HEIGHT
        ),
        (0, 8, 12, 16, 20)
    );
    assert_eq!((SLOT_TEXTURE, SLOT_FENCE_VALUE), (40, 48));
    assert_eq!((CONSUMER_TEXTURES, CONSUMER_PID), (1 << 32, 0xffff_ffff));
    assert_eq!((STATE_OPEN, STATE_CLOSED, MIN_SLOTS), (1, 2, 2));
}
