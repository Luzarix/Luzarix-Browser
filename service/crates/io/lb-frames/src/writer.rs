//! The writer of a ring (`docs/reference/frames.md`, "Writer"): for each frame the slot after the newest, its sequence made
//! odd, pixels, slot entry and metadata written, the sequence made even (release), then `latest` and `published`,
//! and every registered consumer woken. Dropping the writer marks the ring closed.

use std::sync::atomic::{Ordering, fence};

use lb_formats::ring_layout::{
    AT_FEATURES, AT_HEADER_SIZE, AT_LATEST, AT_MAGIC, AT_PUBLISHED, AT_SLOT_COUNT, AT_SLOT_OFFSET,
    AT_SLOT_SIZE, AT_STATE, AT_VERSION, AT_WRITER_PID, FORMAT_XR24, HEADER_SIZE, MAGIC, MAJOR,
    MAX_DAMAGE, META_CONTENT, META_DAMAGE, META_DAMAGE_COUNT, META_DPR_MILLI, META_FRAME, MINOR,
    RECT_SIZE, SLOT_FORMAT, SLOT_FRAME, SLOT_HEIGHT, SLOT_SEQ, SLOT_STRIDE, SLOT_TEXTURE,
    SLOT_TIME_US, SLOT_WIDTH, STATE_CLOSED, STATE_OPEN, WRITER_SLOTS,
};
use lb_platform::shared::{SharedSection, monotonic_us};

use crate::consumers::Wakers;
use crate::error::FrameError;
use crate::layout::{Rect, meta_entry, slot_entry, slot_pixels, slot_size};

/// One frame to publish.
#[derive(Debug, Clone, Copy)]
pub struct FrameIn<'a> {
    /// `height` rows of `stride` bytes (BGRX).
    pub pixels: &'a [u8],
    /// Bytes per row in `pixels` (at least `width × 4`).
    pub stride: u32,
    /// Device pixel ratio × 1000.
    pub dpr_milli: u32,
    /// The page's viewport inside the frame.
    pub content: Rect,
    /// Changed rectangles; empty = the whole frame. More than 8 are merged into their bounding box.
    pub damage: &'a [Rect],
}

/// A ring this process writes.
pub struct FrameWriter {
    name: String,
    section: SharedSection,
    width: u32,
    height: u32,
    slot_size: usize,
    wakers: Wakers,
}

impl std::fmt::Debug for FrameWriter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FrameWriter")
            .field("name", &self.name)
            .field("width", &self.width)
            .field("height", &self.height)
            .finish()
    }
}

impl FrameWriter {
    /// Creates the ring `name` for frames of `width` × `height`.
    pub fn create(name: &str, width: u32, height: u32) -> Result<FrameWriter, FrameError> {
        if width == 0 || height == 0 {
            return Err(FrameError::Layout("empty frame size".into()));
        }
        let slot_size = slot_size(width * 4, height);
        let total = HEADER_SIZE + WRITER_SLOTS as usize * slot_size;
        let (section, existed) = SharedSection::create(name, total).map_err(FrameError::Open)?;
        if existed && section.len() < total {
            return Err(FrameError::Layout(format!(
                "{name}: a smaller ring of that name is open"
            )));
        }
        let writer = FrameWriter {
            name: name.to_string(),
            section,
            width,
            height,
            slot_size,
            wakers: Wakers::default(),
        };
        writer.write_header();
        Ok(writer)
    }

    fn write_header(&self) {
        let header = &self.section;
        let version = u32::from(MAJOR) | (u32::from(MINOR) << 16);
        header.u32_at(AT_VERSION).store(version, Ordering::Relaxed);
        header
            .u32_at(AT_HEADER_SIZE)
            .store(HEADER_SIZE as u32, Ordering::Relaxed);
        header
            .u32_at(AT_SLOT_COUNT)
            .store(WRITER_SLOTS, Ordering::Relaxed);
        header
            .u64_at(AT_SLOT_SIZE)
            .store(self.slot_size as u64, Ordering::Relaxed);
        header
            .u64_at(AT_SLOT_OFFSET)
            .store(HEADER_SIZE as u64, Ordering::Relaxed);
        header
            .u32_at(AT_WRITER_PID)
            .store(std::process::id(), Ordering::Relaxed);
        header.u32_at(AT_FEATURES).store(0, Ordering::Relaxed);
        header.u32_at(AT_STATE).store(STATE_OPEN, Ordering::Relaxed);
        header.u32_at(AT_MAGIC).store(MAGIC, Ordering::Release);
    }

    /// The ring's name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Publishes one frame of the ring's size; returns its number.
    pub fn publish(&mut self, input: &FrameIn<'_>) -> Result<u64, FrameError> {
        let row = self.width as usize * 4;
        let needed = (self.height as usize - 1) * input.stride as usize + row;
        if (input.stride as usize) < row || input.pixels.len() < needed {
            return Err(FrameError::Layout(
                "the pixels do not fill the frame".into(),
            ));
        }
        let header = &self.section;
        let slot = (header.u32_at(AT_LATEST).load(Ordering::Relaxed) + 1) % WRITER_SLOTS;
        let frame = header.u64_at(AT_PUBLISHED).load(Ordering::Relaxed) + 1;
        let seq = header.u64_at(slot_entry(slot, SLOT_SEQ));
        let begin = seq.load(Ordering::Relaxed) | 1;
        seq.store(begin, Ordering::Relaxed);
        fence(Ordering::Release);
        self.write_pixels(slot, input, row);
        self.write_entry(slot, frame);
        self.write_meta(slot, frame, input);
        seq.store(begin + 1, Ordering::Release);
        header.u32_at(AT_LATEST).store(slot, Ordering::Release);
        header.u64_at(AT_PUBLISHED).store(frame, Ordering::Release);
        self.wakers.wake(&self.section, &self.name);
        Ok(frame)
    }

    fn write_pixels(&self, slot: u32, input: &FrameIn<'_>, row: usize) {
        let base = slot_pixels(slot, self.slot_size);
        let stride = input.stride as usize;
        if stride == row {
            self.section
                .write(base, &input.pixels[..row * self.height as usize]);
            return;
        }
        for line in 0..self.height as usize {
            let from = line * stride;
            self.section
                .write(base + line * row, &input.pixels[from..from + row]);
        }
    }

    fn write_entry(&self, slot: u32, frame: u64) {
        let at = |member| slot_entry(slot, member);
        let header = &self.section;
        header
            .u64_at(at(SLOT_FRAME))
            .store(frame, Ordering::Relaxed);
        header
            .u64_at(at(SLOT_TIME_US))
            .store(monotonic_us(), Ordering::Relaxed);
        header
            .u32_at(at(SLOT_WIDTH))
            .store(self.width, Ordering::Relaxed);
        header
            .u32_at(at(SLOT_HEIGHT))
            .store(self.height, Ordering::Relaxed);
        header
            .u32_at(at(SLOT_STRIDE))
            .store(self.width * 4, Ordering::Relaxed);
        header
            .u32_at(at(SLOT_FORMAT))
            .store(FORMAT_XR24, Ordering::Relaxed);
        header.u32_at(at(SLOT_TEXTURE)).store(0, Ordering::Relaxed);
    }

    fn write_meta(&self, slot: u32, frame: u64, input: &FrameIn<'_>) {
        let at = |member| meta_entry(slot, member);
        let header = &self.section;
        let damage: Vec<Rect> = if input.damage.len() > MAX_DAMAGE {
            let merged = input.damage.iter().copied().reduce(Rect::union);
            merged.into_iter().collect()
        } else {
            input.damage.to_vec()
        };
        header
            .u64_at(at(META_FRAME))
            .store(frame, Ordering::Relaxed);
        header
            .u32_at(at(META_DPR_MILLI))
            .store(input.dpr_milli, Ordering::Relaxed);
        header
            .u32_at(at(META_DAMAGE_COUNT))
            .store(damage.len() as u32, Ordering::Relaxed);
        header.write(at(META_CONTENT), &input.content.to_bytes());
        for (index, rect) in damage.iter().enumerate() {
            header.write(at(META_DAMAGE + index * RECT_SIZE), &rect.to_bytes());
        }
    }
}

impl Drop for FrameWriter {
    fn drop(&mut self) {
        self.section
            .u32_at(AT_STATE)
            .store(STATE_CLOSED, Ordering::Release);
        self.wakers.wake(&self.section, &self.name);
    }
}
