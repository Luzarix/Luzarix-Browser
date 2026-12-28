//! Byte offsets of the frame ring (`docs/reference/frames.md`). Header and slot table are those of the emulator's `lfr/1`, so
//! one reader reads both; texture frames follow the emulator's `lfr` 1.1 (ADR 0001), and the browser adds frame
//! metadata in header bytes both leave reserved (minor version 1).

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

/// End of the bytes the browser's metadata uses; the rest of the header is reserved (0).
pub const USED_END: usize = AT_META + MAX_SLOTS * META_ENTRY;

/// `state` values.
pub const STATE_OPEN: u32 = 1;
/// The writer closed the ring; a ring of the same name follows on a size change.
pub const STATE_CLOSED: u32 = 2;
/// Fewest slots a reader accepts.
pub const MIN_SLOTS: u32 = 2;

/// `lfr` 1.1 (emulator ADR 0017, ADR 0001 here): `features` (u32, atomic).
pub const AT_FEATURES: usize = 52;
/// `features` bit: the writer publishes texture frames.
pub const FEATURE_TEXTURES: u32 = 1;
/// `lfr` 1.1 texture block (64 bytes), valid with [`FEATURE_TEXTURES`].
pub const AT_TEXTURE_BLOCK: usize = 384;
/// Texture block: LUID of the DXGI adapter that holds the textures (u64).
pub const TEX_ADAPTER_LUID: usize = 0;
/// Texture block: DXGI format of the textures (u32).
pub const TEX_DXGI_FORMAT: usize = 8;
/// Texture block: number of textures (u32, = `slot_count`).
pub const TEX_COUNT: usize = 12;
/// Texture block: width (u32).
pub const TEX_WIDTH: usize = 16;
/// Texture block: height (u32).
pub const TEX_HEIGHT: usize = 20;
/// Size of the texture block.
pub const TEXTURE_BLOCK: usize = 64;
/// Slot entry, 1.1: `texture` (u32), 1 + the shared texture holding the frame, 0 = none.
pub const SLOT_TEXTURE: usize = 40;
/// Slot entry, 1.1: `fence_value` (u64), the frame is complete in its texture at this fence value.
pub const SLOT_FENCE_VALUE: usize = 48;
/// Consumer entry bit (1.1): a texture consumer, which needs no pixels.
pub const CONSUMER_TEXTURES: u64 = 1 << 32;
/// Consumer entry: the pid bits.
pub const CONSUMER_PID: u64 = 0xffff_ffff;

/// DRM fourcc `XR24`: bytes B, G, R, X (BGRA with the alpha ignored) — the pixel format of browser frames.
pub const FORMAT_XR24: u32 = u32::from_le_bytes(*b"XR24");

// The browser's members and those of lfr 1.1 stay inside bytes lfr/1 leaves reserved and never overlap; checked
// when the crate compiles.
const _: () = assert!(AT_SLOTS + MAX_SLOTS * SLOT_ENTRY <= AT_TEXTURE_BLOCK);
const _: () = assert!(AT_TEXTURE_BLOCK + TEXTURE_BLOCK <= AT_META);
const _: () = assert!(META_CONTENT + RECT_SIZE <= META_DAMAGE);
const _: () = assert!(META_DAMAGE + MAX_DAMAGE * RECT_SIZE <= META_ENTRY);
const _: () = assert!(USED_END <= HEADER_SIZE);
const _: () = assert!(SLOT_FORMAT + 4 <= SLOT_TEXTURE && SLOT_FENCE_VALUE + 8 <= SLOT_ENTRY);
const _: () = assert!(AT_LATEST + 4 <= AT_FEATURES && AT_FEATURES + 4 <= AT_CONSUMERS);
