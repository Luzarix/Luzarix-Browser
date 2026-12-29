//! The reader of a ring (`docs/reference/frames.md`, "Reader"): opens it by name, checks `magic` and `major`, registers to be
//! woken (or polls `published`), and copies the newest complete frame — the slot's sequence read before and after the
//! copy must be the same even value, otherwise the frame was being overwritten and is skipped.

use std::sync::atomic::{Ordering, fence};
use std::time::Duration;

use lb_formats::ring_layout::{
    AT_FEATURES, AT_LATEST, AT_MAGIC, AT_PUBLISHED, AT_SLOT_COUNT, AT_SLOT_SIZE, AT_STATE,
    AT_TEXTURE_BLOCK, AT_VERSION, FEATURE_TEXTURES, HEADER_SIZE, MAGIC, MAJOR, MAX_DAMAGE,
    MAX_SLOTS, META_CONTENT, META_DAMAGE, META_DAMAGE_COUNT, META_DPR_MILLI, META_FRAME, MIN_SLOTS,
    RECT_SIZE, SLOT_FENCE_VALUE, SLOT_FORMAT, SLOT_FRAME, SLOT_HEIGHT, SLOT_SEQ, SLOT_STRIDE,
    SLOT_TEXTURE, SLOT_TIME_US, SLOT_WIDTH, STATE_CLOSED, TEX_ADAPTER_LUID, TEX_COUNT,
    TEX_DXGI_FORMAT, TEX_HEIGHT, TEX_WIDTH,
};
use lb_platform::shared::SharedSection;

use crate::consumers::{Registration, register, release};
use crate::error::FrameError;
use crate::layout::{Frame, Rect, TextureBlock, meta_entry, slot_entry, slot_pixels};

/// An open ring; dropping it gives its consumer entry back.
pub struct FrameReader {
    name: String,
    section: SharedSection,
    slot_count: u32,
    slot_size: usize,
    registration: Option<Registration>,
}

impl std::fmt::Debug for FrameReader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FrameReader")
            .field("name", &self.name)
            .finish()
    }
}

impl FrameReader {
    /// Opens the ring `name` and checks its header.
    pub fn open(name: &str) -> Result<FrameReader, FrameError> {
        let section = SharedSection::open(name).map_err(FrameError::Open)?;
        if section.len() < HEADER_SIZE || section.u32_at(AT_MAGIC).load(Ordering::Acquire) != MAGIC
        {
            return Err(FrameError::Layout("not a frame ring".into()));
        }
        let major = section.u32_at(AT_VERSION).load(Ordering::Relaxed) & 0xffff;
        if major != u32::from(MAJOR) {
            return Err(FrameError::Layout(format!("major version {major}")));
        }
        let slot_count = section.u32_at(AT_SLOT_COUNT).load(Ordering::Relaxed);
        let slot_size = section.u64_at(AT_SLOT_SIZE).load(Ordering::Relaxed) as usize;
        let fits = HEADER_SIZE + slot_count as usize * slot_size <= section.len();
        if !(MIN_SLOTS..=MAX_SLOTS as u32).contains(&slot_count) || !fits {
            return Err(FrameError::Layout("slots do not fit the ring".into()));
        }
        Ok(FrameReader {
            name: name.to_string(),
            section,
            slot_count,
            slot_size,
            registration: None,
        })
    }

    /// Registers to be woken after each frame (as a texture consumer with `textures`).
    pub fn register(&mut self, textures: bool) -> Result<(), FrameError> {
        if self.registration.is_none() {
            self.registration = Some(register(&self.section, &self.name, textures)?);
        }
        Ok(())
    }

    /// Waits for the writer's wake-up (registered readers) or `timeout`; true when woken.
    pub fn wait(&self, timeout: Duration) -> bool {
        match &self.registration {
            Some(registration) => registration.event.wait(timeout),
            None => {
                std::thread::sleep(timeout);
                false
            }
        }
    }

    /// Frames published so far.
    pub fn published(&self) -> u64 {
        self.section.u64_at(AT_PUBLISHED).load(Ordering::Acquire)
    }

    /// Whether the writer closed the ring (a ring of the same name follows on a size change).
    pub fn closed(&self) -> bool {
        self.section.u32_at(AT_STATE).load(Ordering::Acquire) == STATE_CLOSED
    }

    /// The ring's texture block when the writer publishes texture frames (`lfr` 1.1).
    pub fn textures(&self) -> Option<TextureBlock> {
        let header = &self.section;
        if header.u32_at(AT_FEATURES).load(Ordering::Acquire) & FEATURE_TEXTURES == 0 {
            return None;
        }
        let at = |member| AT_TEXTURE_BLOCK + member;
        Some(TextureBlock {
            adapter_luid: header.u64_at(at(TEX_ADAPTER_LUID)).load(Ordering::Relaxed),
            dxgi_format: header.u32_at(at(TEX_DXGI_FORMAT)).load(Ordering::Relaxed),
            count: header.u32_at(at(TEX_COUNT)).load(Ordering::Relaxed),
            width: header.u32_at(at(TEX_WIDTH)).load(Ordering::Relaxed),
            height: header.u32_at(at(TEX_HEIGHT)).load(Ordering::Relaxed),
        })
    }

    /// The newest complete frame without its pixels (texture consumers): its entry, metadata, texture and fence
    /// value; `None` before the first frame or when the slot was being overwritten.
    pub fn read_entry(&self) -> Option<Frame> {
        if self.published() == 0 {
            return None;
        }
        let slot = self.section.u32_at(AT_LATEST).load(Ordering::Acquire) % self.slot_count;
        let seq = self.section.u64_at(slot_entry(slot, SLOT_SEQ));
        let before = seq.load(Ordering::Acquire);
        if before % 2 == 1 {
            return None;
        }
        let mut frame = self.entry(slot)?;
        self.meta(slot, &mut frame);
        fence(Ordering::Acquire);
        (seq.load(Ordering::Relaxed) == before).then_some(frame)
    }

    /// The newest complete frame, its pixels copied into `pixels`; `None` before the first frame, for a texture-only
    /// frame, or when the frame was overwritten while being copied.
    pub fn read(&self, pixels: &mut Vec<u8>) -> Option<Frame> {
        if self.published() == 0 {
            return None;
        }
        let slot = self.section.u32_at(AT_LATEST).load(Ordering::Acquire) % self.slot_count;
        let seq = self.section.u64_at(slot_entry(slot, SLOT_SEQ));
        let before = seq.load(Ordering::Acquire);
        if before % 2 == 1 {
            return None;
        }
        let mut frame = self.entry(slot)?;
        let size = frame.stride as usize * frame.height as usize;
        if size == 0 || size > self.slot_size {
            return None;
        }
        pixels.resize(size, 0);
        self.section.read(slot_pixels(slot, self.slot_size), pixels);
        self.meta(slot, &mut frame);
        fence(Ordering::Acquire);
        (seq.load(Ordering::Relaxed) == before).then_some(frame)
    }

    fn entry(&self, slot: u32) -> Option<Frame> {
        let at = |member| slot_entry(slot, member);
        let header = &self.section;
        Some(Frame {
            frame: header.u64_at(at(SLOT_FRAME)).load(Ordering::Relaxed),
            time_us: header.u64_at(at(SLOT_TIME_US)).load(Ordering::Relaxed),
            width: header.u32_at(at(SLOT_WIDTH)).load(Ordering::Relaxed),
            height: header.u32_at(at(SLOT_HEIGHT)).load(Ordering::Relaxed),
            stride: header.u32_at(at(SLOT_STRIDE)).load(Ordering::Relaxed),
            format: header.u32_at(at(SLOT_FORMAT)).load(Ordering::Relaxed),
            dpr_milli: 0,
            content: Rect::default(),
            damage: Vec::new(),
            texture: header.u32_at(at(SLOT_TEXTURE)).load(Ordering::Relaxed),
            fence_value: header.u64_at(at(SLOT_FENCE_VALUE)).load(Ordering::Relaxed),
        })
    }

    /// The browser's metadata, when its entry belongs to this frame (an emulator ring has none).
    fn meta(&self, slot: u32, frame: &mut Frame) {
        let at = |member| meta_entry(slot, member);
        let header = &self.section;
        if header.u64_at(at(META_FRAME)).load(Ordering::Relaxed) != frame.frame {
            return;
        }
        frame.dpr_milli = header.u32_at(at(META_DPR_MILLI)).load(Ordering::Relaxed);
        let mut rect = [0u8; RECT_SIZE];
        header.read(at(META_CONTENT), &mut rect);
        frame.content = Rect::from_bytes(&rect);
        let count = header.u32_at(at(META_DAMAGE_COUNT)).load(Ordering::Relaxed) as usize;
        for index in 0..count.min(MAX_DAMAGE) {
            header.read(at(META_DAMAGE + index * RECT_SIZE), &mut rect);
            frame.damage.push(Rect::from_bytes(&rect));
        }
    }
}

impl Drop for FrameReader {
    fn drop(&mut self) {
        if let Some(registration) = &self.registration {
            release(&self.section, registration);
        }
    }
}
