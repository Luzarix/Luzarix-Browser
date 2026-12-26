//! How a device looks to a site from outside, and which devices a site takes for one computer (ADR 0018). A site that
//! ties visits together without cookies does not ask for equal answers: Fingerprint's demo, asked on 2026-12-26 and 27,
//! knew a graphics card with the same processors and screen again from any address, and from one address every device
//! with as many logical processors, whatever its card, memory, screen, theme, text and fonts.

use super::Device;
use super::text_rendering::TextRendering;
use super::theme::Theme;
use crate::catalog_ref::SetId;

/// The look of a device.
#[derive(Debug, Clone, PartialEq)]
pub struct Look {
    cores: u16,
    card: SetId,
    /// Size of the primary display.
    size: Option<[u32; 2]>,
    /// Usable size and scale of the primary display.
    desktop: Option<([u32; 2], f64)>,
    theme: Theme,
    text_rendering: Option<TextRendering>,
}

/// The profiles a site can take for the same computer as a device; the fewer, the better, the first count before the
/// second and that before the third.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Twins {
    /// Wherever they come from: the same card, processors and screen.
    pub anywhere: usize,
    /// Because they come from the same address, too: as many processors.
    pub at_one_address: usize,
    /// All that is drawn and shown is the same, though the card is another.
    pub lookalikes: usize,
}

impl Look {
    /// The look of `device`.
    pub fn of(device: &Device) -> Look {
        let screen = device.screens.first();
        Look {
            cores: device.cpu.cores,
            card: device.gpu.set.clone(),
            size: screen.map(|s| [s.width, s.height]),
            desktop: screen.map(|s| ([s.avail_width, s.avail_height], s.dpr)),
            theme: device.theme,
            text_rendering: device.text_rendering,
        }
    }

    /// Whether a site knows `other` as the same computer from any address.
    pub fn one_computer(&self, other: &Look) -> bool {
        self.cores == other.cores && self.card == other.card && self.size == other.size
    }

    /// Whether a site takes both for the same computer when they come from one address.
    pub fn one_at_an_address(&self, other: &Look) -> bool {
        self.cores == other.cores
    }

    /// Whether pages look and are drawn alike on both.
    pub fn lookalike(&self, other: &Look) -> bool {
        let shown = |look: &Look| (look.size, look.desktop, look.theme, look.text_rendering);
        self.cores == other.cores && shown(self) == shown(other)
    }
}

impl Twins {
    /// Counts `other`, another profile's look, against `look`; `same_address`: both come from one address.
    pub fn count(&mut self, look: &Look, other: &Look, same_address: bool) {
        self.anywhere += usize::from(look.one_computer(other));
        self.at_one_address += usize::from(same_address && look.one_at_an_address(other));
        self.lookalikes += usize::from(look.lookalike(other));
    }
}
