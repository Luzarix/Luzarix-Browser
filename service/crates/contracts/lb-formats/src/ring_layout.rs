//! Byte offsets of the frame ring (`docs/frames.md`). Header and slot table are those of the emulator's `lfr/1`, so
//! one reader reads both; the browser adds frame metadata and texture handles in header bytes `lfr/1` leaves
//! reserved (minor version 1).

/// `LFR1`.
pub const MAGIC: u32 = u32::from_le_bytes(*b"LFR1");
/// Major version.
pub const MAJOR: u16 = 1;
/// Minor version written by the browser: header bytes 512–1575 carry meaning.
pub const MINOR: u16 = 1;
/// Size of the header; slot 0 starts here.
pub const HEADER_SIZE: usize = 4096;
/// Slots a writer creates.
pub const WRITER_SLOTS: u32 = 3;
/// Most slots and metadata entries.
pub const MAX_SLOTS: usize = 4;
/// Consumer entries.
pub const MAX_CONSUMERS: usize = 8;

/// Header members (`lfr/1`).
pub const AT_MAGIC: usize = 0;
/// `major` (u16) then `minor` (u16).
pub const AT_VERSION: usize = 4;
/// `header_size` (u32).
pub const AT_HEADER_SIZE: usize = 8;
/// `slot_count` (u32).
pub const AT_SLOT_COUNT: usize = 12;
/// `slot_size` (u64); 0 for a texture ring.
pub const AT_SLOT_SIZE: usize = 16;
/// `slot_offset` (u64).
pub const AT_SLOT_OFFSET: usize = 24;
/// `writer_pid` (u32).
pub const AT_WRITER_PID: usize = 32;
/// `state` (u32, atomic): 1 open, 2 closed.
pub const AT_STATE: usize = 36;
/// `published` (u64, atomic).
pub const AT_PUBLISHED: usize = 40;
/// `latest` (u32, atomic).
pub const AT_LATEST: usize = 48;
/// `consumers` (8 × u64, atomic).
pub const AT_CONSUMERS: usize = 64;
/// Slot table: 4 entries of [`SLOT_ENTRY`] bytes.
pub const AT_SLOTS: usize = 128;
/// Size of a slot table entry.
pub const SLOT_ENTRY: usize = 64;

/// Slot entry members (`lfr/1`): `seq` (u64, atomic, odd while written).
pub const SLOT_SEQ: usize = 0;
/// `frame` (u64).
pub const SLOT_FRAME: usize = 8;
/// `time_us` (u64), host monotonic clock.
pub const SLOT_TIME_US: usize = 16;
/// `width` (u32).
pub const SLOT_WIDTH: usize = 24;
/// `height` (u32).
pub const SLOT_HEIGHT: usize = 28;
/// `stride` (u32); 0 for a texture slot.
pub const SLOT_STRIDE: usize = 32;
/// `format` (u32, DRM fourcc).
pub const SLOT_FORMAT: usize = 36;

/// Browser frame metadata: 4 entries of [`META_ENTRY`] bytes, entry `i` describes slot `i`.
pub const AT_META: usize = 512;
/// Size of a metadata entry.
pub const META_ENTRY: usize = 256;
/// `frame` (u64): equals the slot's `frame` when the entry belongs to that frame.
pub const META_FRAME: usize = 0;
/// `dpr_milli` (u32): device pixel ratio × 1000.
pub const META_DPR_MILLI: usize = 8;
/// `damage_count` (u32): 0 = the whole frame changed; at most [`MAX_DAMAGE`].
pub const META_DAMAGE_COUNT: usize = 12;
/// Content rectangle (4 × u32: x, y, width, height in frame pixels): the page's viewport inside the frame.
pub const META_CONTENT: usize = 16;
/// Damage rectangles (each 4 × u32), changed since the previous frame of this ring.
pub const META_DAMAGE: usize = 32;
/// Most damage rectangles; more are merged into their bounding box.
pub const MAX_DAMAGE: usize = 8;
/// Size of one rectangle.
pub const RECT_SIZE: usize = 16;

/// Texture ring: shared handles of the slot textures in the consumer's process (4 × u64).
pub const AT_TEXTURES: usize = 1536;
/// Texture ring: LUID of the GPU adapter that holds the textures (u64).
pub const AT_ADAPTER_LUID: usize = 1568;
/// End of the bytes the browser uses; the rest of the header is reserved (0).
pub const USED_END: usize = 1576;

/// DRM fourcc `XR24`: bytes B, G, R, X (BGRA with the alpha ignored) — the pixel format of browser frames.
pub const FORMAT_XR24: u32 = u32::from_le_bytes(*b"XR24");

// The browser's members stay inside bytes lfr/1 leaves reserved; checked when the crate compiles.
const _: () = assert!(AT_SLOTS + MAX_SLOTS * SLOT_ENTRY <= AT_META);
const _: () = assert!(AT_META + MAX_SLOTS * META_ENTRY <= AT_TEXTURES);
const _: () = assert!(META_CONTENT + RECT_SIZE <= META_DAMAGE);
const _: () = assert!(META_DAMAGE + MAX_DAMAGE * RECT_SIZE <= META_ENTRY);
const _: () = assert!(AT_TEXTURES + MAX_SLOTS * 8 <= AT_ADAPTER_LUID);
const _: () = assert!(AT_ADAPTER_LUID + 8 <= USED_END && USED_END <= HEADER_SIZE);
