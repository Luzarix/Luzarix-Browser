//! Consumer entries: a reader takes a free entry (compare-exchange from 0, or from the entry of a process that has
//! ended) after creating its event, so the writer can wake it; the low 32 bits are its pid, bit 32 marks a texture
//! consumer (`lfr` 1.1). The writer keeps the events of the registered consumers open and signals them after each
//! frame.

use std::sync::atomic::Ordering;

use lb_formats::ring_layout::{CONSUMER_PID, CONSUMER_TEXTURES, MAX_CONSUMERS};
use lb_platform::shared::{NamedEvent, SharedSection, process_alive};

use crate::error::FrameError;
use crate::layout::{consumer_entry, consumer_event};

/// A registered consumer.
#[derive(Debug)]
pub struct Registration {
    /// Its entry.
    pub index: usize,
    /// The value stored in the entry.
    pub entry: u64,
    /// Its event.
    pub event: NamedEvent,
}

/// Registers this process with `ring` (as a texture consumer with `textures`).
pub fn register(
    section: &SharedSection,
    ring: &str,
    textures: bool,
) -> Result<Registration, FrameError> {
    let entry = u64::from(std::process::id()) | if textures { CONSUMER_TEXTURES } else { 0 };
    for index in 0..MAX_CONSUMERS {
        let slot = section.u64_at(consumer_entry(index));
        let seen = slot.load(Ordering::Acquire);
        if seen != 0 && process_alive((seen & CONSUMER_PID) as u32) {
            continue;
        }
        let event = NamedEvent::create(&consumer_event(ring, index)).map_err(FrameError::Open)?;
        if slot
            .compare_exchange(seen, entry, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
        {
            return Ok(Registration {
                index,
                entry,
                event,
            });
        }
    }
    Err(FrameError::Full)
}

/// Gives the entry back (only if it is still ours).
pub fn release(section: &SharedSection, registration: &Registration) {
    let _ = section
        .u64_at(consumer_entry(registration.index))
        .compare_exchange(registration.entry, 0, Ordering::AcqRel, Ordering::Acquire);
}

/// The writer's view of the consumers: the event of each registered entry, reopened when the entry changes.
#[derive(Debug, Default)]
pub struct Wakers {
    open: [Option<(u64, NamedEvent)>; MAX_CONSUMERS],
}

impl Wakers {
    /// Signals every registered consumer of `ring`.
    pub fn wake(&mut self, section: &SharedSection, ring: &str) {
        for (index, open) in self.open.iter_mut().enumerate() {
            let entry = section
                .u64_at(consumer_entry(index))
                .load(Ordering::Acquire);
            if entry & CONSUMER_PID == 0 {
                *open = None;
                continue;
            }
            if open.as_ref().is_none_or(|(seen, _)| *seen != entry) {
                *open = NamedEvent::open(&consumer_event(ring, index))
                    .ok()
                    .map(|event| (entry, event));
            }
            if let Some((_, event)) = open {
                event.set();
            }
        }
    }

    /// Whether a registered consumer wants pixels (not a texture-only consumer).
    pub fn pixels_wanted(section: &SharedSection) -> bool {
        (0..MAX_CONSUMERS).any(|index| {
            let entry = section
                .u64_at(consumer_entry(index))
                .load(Ordering::Acquire);
            entry & CONSUMER_PID != 0 && entry & CONSUMER_TEXTURES == 0
        })
    }
}
