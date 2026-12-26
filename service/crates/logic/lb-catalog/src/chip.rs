//! What the computer at hand tells about its own card and the ones like it (ADR 0017): what the browser gives on it now; it
//! was sold with it, however weak it is; and when the graphics are a part of the processor both are sold as one, so the
//! number of logical processors is known: this computer's for its own, those of the processors that were sold for others.

use crate::Catalog;
use crate::family;
use crate::names::{gpu_name, gpu_vendor};
use crate::records::cards::SoldIn;
use crate::records::gpu::GpuSetRecord;

/// The computer at hand; 0 is "not known".
#[derive(Debug, Clone, Copy, Default)]
pub struct AtHand {
    /// Its logical processors.
    pub cores: u16,
    /// Its memory in GB.
    pub memory_gb: u16,
}

impl Catalog {
    /// Whether the set is the one read of the computer's own card.
    pub fn is_own(&self, set: &GpuSetRecord) -> bool {
        self.own.as_ref() == Some(&set.reference())
    }

    /// The set with the limits, extensions and features that the browser gives on the computer's own card now. They are
    /// those of the architecture and of Chrome's version: a browser that was updated has the new ones, on whatever card of
    /// that architecture. `None` when the set's card is another one, or nothing was read.
    pub fn as_read(&self, set: &GpuSetRecord) -> Option<GpuSetRecord> {
        let own = self.own_gpu()?;
        let family = |set| family::card_of(&self.gpu_cards, set).map(|(family, _)| &family.id);
        let same_card = set.unmasked_renderer == own.unmasked_renderer;
        let one = same_card || family(own).is_some_and(|own| family(set) == Some(own));
        one.then(|| GpuSetRecord {
            webgl: own.webgl.clone(),
            webgl2: own.webgl2.clone(),
            webgpu: own.webgpu.clone(),
            ..set.clone()
        })
    }

    /// What the weakest computer sold with the set's card had.
    pub fn sold_with(&self, set: &GpuSetRecord, at_hand: AtHand) -> Option<SoldIn> {
        let listed = family::sold_in(&self.gpu_cards, set);
        let own = self.is_own(set);
        let mut sold = listed.or_else(|| unlisted(set).filter(|_| own))?;
        if own {
            let least = |listed: u16, real: u16| if real == 0 { listed } else { listed.min(real) };
            sold.least_cores = least(sold.least_cores, at_hand.cores);
            sold.least_memory_gb = least(sold.least_memory_gb, at_hand.memory_gb);
        }
        Some(sold)
    }

    /// The numbers of logical processors that come with the set's card, when it is a part of a processor; empty when
    /// any can.
    pub fn chip_cores(&self, set: &GpuSetRecord, at_hand: AtHand) -> Vec<u16> {
        if self.is_own(set) && in_processor(set) && at_hand.cores > 0 {
            return vec![at_hand.cores];
        }
        let card = family::card_of(&self.gpu_cards, set).map(|(_, card)| card);
        let chip = card.and_then(|card| card.chip.as_ref());
        chip.map(|chip| chip.cores.clone()).unwrap_or_default()
    }
}

/// Intel's graphics in a processor have next to no memory of their own, in MiB; its cards have gigabytes, under names of
/// the same kind.
const OWN_MEMORY_MB: u32 = 1024;

/// A card with more memory than this, in MiB, that no list knows: our estimate is that it is not paired with fewer
/// logical processors and less memory (GB) than every generation that is listed.
const UNLISTED_CARD_MB: u32 = 3 * 1024;
const LEAST_WITH_A_CARD: AtHand = AtHand {
    cores: 4,
    memory_gb: 8,
};

/// What is assumed of the computers with a card nobody listed; nothing of a small or old one.
fn unlisted(set: &GpuSetRecord) -> Option<SoldIn> {
    let large = set.vram_mb.is_some_and(|mb| mb > UNLISTED_CARD_MB);
    (large && !in_processor(set)).then(|| SoldIn {
        class: set.classes.first().cloned().unwrap_or_default(),
        least_cores: LEAST_WITH_A_CARD.cores,
        least_memory_gb: LEAST_WITH_A_CARD.memory_gb,
        no_screens: Vec::new(),
        reference: "our estimate".into(),
    })
}

/// Whether the set's card is a part of a processor. AMD's are told by name, as the memory set aside for them can be of
/// any size: `AMD Radeon(TM) Graphics`, `AMD Radeon 780M Graphics`, `AMD Radeon(TM) 610M`, but not `Radeon(TM) RX 460
/// Graphics`.
pub fn in_processor(set: &GpuSetRecord) -> bool {
    let name = gpu_name(&set.unmasked_renderer);
    match gpu_vendor(&set.unmasked_renderer).as_str() {
        "intel" => set.vram_mb.is_none_or(|mb| mb <= OWN_MEMORY_MB),
        "amd" => (name.ends_with("Graphics") || ends_in_a_chip(&name)) && !numbered_rx(&name),
        _ => false,
    }
}

/// `RX 460`, not `RX Vega 10`.
fn numbered_rx(name: &str) -> bool {
    let model = name.split_once("RX ").map(|(_, model)| model);
    model.is_some_and(|model| model.starts_with(|c: char| c.is_ascii_digit()))
}

/// `610M` to `890M`, not the cards of older laptops: `R7 M340`, `HD 8670M`.
fn ends_in_a_chip(name: &str) -> bool {
    let last = name.rsplit(' ').next().unwrap_or_default();
    let number = last.strip_suffix('M').unwrap_or_default();
    number.len() == 3 && number.bytes().all(|b| b.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::in_processor;

    #[test]
    fn graphics_in_processors_and_cards() {
        let mut set = crate::builtin::catalog().expect("catalogue").gpu_sets[0].clone();
        let mut is = |vendor: &str, name: &str, memory: Option<u32>| {
            set.unmasked_renderer =
                format!("ANGLE ({vendor}, {name} (0x00001234) Direct3D11 vs_5_0 ps_5_0, D3D11)");
            set.vram_mb = memory;
            in_processor(&set)
        };
        assert!(is("Intel", "Intel(R) Iris(R) Xe Graphics", Some(128)));
        assert!(is("Intel", "Intel(R) Arc(TM) 140V GPU (16GB)", Some(128)));
        assert!(!is("Intel", "Intel(R) Arc(TM) B580 Graphics", Some(12_100)));
        assert!(is("AMD", "AMD Radeon(TM) Graphics", Some(2018)));
        assert!(is("AMD", "AMD Radeon 780M Graphics", Some(4066)));
        assert!(is("AMD", "AMD Radeon(TM) RX Vega 10 Graphics", None));
        assert!(is("AMD", "AMD Radeon(TM) 610M", Some(485)));
        assert!(!is("AMD", "Radeon(TM) RX 460 Graphics", Some(2017)));
        assert!(!is("AMD", "Radeon RX 550M", Some(2017)));
        assert!(!is("AMD", "AMD Radeon RX 6600", Some(8156)));
        assert!(!is("NVIDIA", "NVIDIA GeForce GT 1030", Some(1986)));
    }
}
