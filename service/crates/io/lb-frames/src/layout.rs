//! Places in a ring (offsets of `lb-formats` `ring_layout`), names of its objects, and the frame a reader gets.

use lb_formats::ring_layout::{
    AT_CONSUMERS, AT_META, AT_SLOTS, HEADER_SIZE, META_ENTRY, SLOT_ENTRY,
};

/// A rectangle in frame pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rect {
    /// Left.
    pub x: u32,
    /// Top.
    pub y: u32,
    /// Width.
    pub width: u32,
    /// Height.
    pub height: u32,
}

impl Rect {
    /// The smallest rectangle holding both.
    pub fn union(self, other: Rect) -> Rect {
        let right = (self.x + self.width).max(other.x + other.width);
        let bottom = (self.y + self.height).max(other.y + other.height);
        let (x, y) = (self.x.min(other.x), self.y.min(other.y));
        Rect {
            x,
            y,
            width: right - x,
            height: bottom - y,
        }
    }

    /// The four `u32` as stored.
    pub fn to_bytes(self) -> [u8; 16] {
        let mut out = [0u8; 16];
        for (index, value) in [self.x, self.y, self.width, self.height]
            .into_iter()
            .enumerate()
        {
            out[index * 4..index * 4 + 4].copy_from_slice(&value.to_le_bytes());
        }
        out
    }

    /// From the stored bytes.
    pub fn from_bytes(bytes: &[u8]) -> Rect {
        let at = |index: usize| {
            let mut word = [0u8; 4];
            word.copy_from_slice(&bytes[index * 4..index * 4 + 4]);
            u32::from_le_bytes(word)
        };
        Rect {
            x: at(0),
            y: at(1),
            width: at(2),
            height: at(3),
        }
    }
}

/// A frame read from a ring.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    /// Frame number.
    pub frame: u64,
    /// Capture time (host monotonic clock, µs).
    pub time_us: u64,
    /// Pixels.
    pub width: u32,
    /// Pixels.
    pub height: u32,
    /// Bytes per row in the copy (`height` rows).
    pub stride: u32,
    /// DRM fourcc (`XR24`).
    pub format: u32,
    /// Device pixel ratio × 1000 (0 without browser metadata).
    pub dpr_milli: u32,
    /// The page's viewport inside the frame (empty without browser metadata).
    pub content: Rect,
    /// Changed rectangles since the previous frame; empty = the whole frame.
    pub damage: Vec<Rect>,
    /// `lfr` 1.1: 1 + the shared texture holding the frame, 0 = none.
    pub texture: u32,
    /// `lfr` 1.1: the frame is complete in its texture once the ring's fence reaches this value.
    pub fence_value: u64,
}

/// The texture block of a ring that publishes texture frames (`lfr` 1.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextureBlock {
    /// LUID of the adapter holding the textures (low part | high part << 32).
    pub adapter_luid: u64,
    /// DXGI format of the textures.
    pub dxgi_format: u32,
    /// Number of textures (`<ring>-t0` …).
    pub count: u32,
    /// Pixels.
    pub width: u32,
    /// Pixels.
    pub height: u32,
}

/// Offset of `member` in the slot table entry of `slot`.
pub fn slot_entry(slot: u32, member: usize) -> usize {
    AT_SLOTS + slot as usize * SLOT_ENTRY + member
}

/// Offset of `member` in the metadata entry of `slot`.
pub fn meta_entry(slot: u32, member: usize) -> usize {
    AT_META + slot as usize * META_ENTRY + member
}

/// Offset of consumer entry `index`.
pub fn consumer_entry(index: usize) -> usize {
    AT_CONSUMERS + index * 8
}

/// Bytes of a slot for `stride` × `height`, rounded up to whole pages.
pub fn slot_size(stride: u32, height: u32) -> usize {
    (stride as usize * height as usize).div_ceil(4096) * 4096
}

/// Offset of slot `slot`'s pixels.
pub fn slot_pixels(slot: u32, slot_size: usize) -> usize {
    HEADER_SIZE + slot as usize * slot_size
}

/// The event of consumer `index` of `ring`.
pub fn consumer_event(ring: &str, index: usize) -> String {
    format!("{ring}-c{index}")
}

/// The shared texture `index` of `ring` (`lfr` 1.1).
pub fn texture_name(ring: &str, index: u32) -> String {
    format!("{ring}-t{index}")
}

/// The shared fence of `ring` (`lfr` 1.1).
pub fn fence_name(ring: &str) -> String {
    format!("{ring}-f")
}
