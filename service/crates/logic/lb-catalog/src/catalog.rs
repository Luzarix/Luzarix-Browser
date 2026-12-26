//! The loaded catalogue and its lookups.

use std::collections::BTreeSet;

use lb_profile_schema::CatalogRef;
use lb_profile_schema::device::os::OsName;

use crate::check;
use crate::collected::os_key;
use crate::family;
use crate::load::{CatalogError, CatalogFile, parse};
use crate::records::Record;
use crate::records::cards::GpuCardsRecord;
use crate::records::codecs::CodecSetRecord;
use crate::records::fonts::FontSetRecord;
use crate::records::gpu::GpuSetRecord;
use crate::records::hardware::HardwareStatsRecord;
use crate::records::keyboard::KeyboardLayoutRecord;
use crate::records::screens::ScreenSetRecord;
use crate::records::voices::VoiceSetRecord;

/// Every record of the catalogue, checked.
#[derive(Debug, Clone, Default)]
pub struct Catalog {
    /// GPU sets: the recorded ones, then those of their sister cards.
    pub gpu_sets: Vec<GpuSetRecord>,
    /// The cards of each GPU architecture.
    pub gpu_cards: Vec<GpuCardsRecord>,
    /// Font sets.
    pub font_sets: Vec<FontSetRecord>,
    /// Voice sets.
    pub voice_sets: Vec<VoiceSetRecord>,
    /// Screen sets.
    pub screens: Vec<ScreenSetRecord>,
    /// Codec sets.
    pub codecs: Vec<CodecSetRecord>,
    /// Keyboard layouts.
    pub keyboard_layouts: Vec<KeyboardLayoutRecord>,
    /// Hardware statistics.
    pub hardware: Vec<HardwareStatsRecord>,
    /// The set of the card this computer's pages are drawn with, once it was read (ADR 0017).
    pub own: Option<CatalogRef>,
}

fn find<'a, R: Record>(records: &'a [R], reference: &CatalogRef) -> Option<&'a R> {
    records
        .iter()
        .find(|r| r.id() == &reference.set && r.version() == reference.version)
}

impl Catalog {
    /// Reads and checks named files (`name`, text).
    pub fn from_files<'a>(
        files: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Result<Catalog, CatalogError> {
        let mut catalog = Catalog::default();
        for (name, text) in files {
            match parse(name, text)? {
                CatalogFile::GpuSets(records) => catalog.gpu_sets.extend(records),
                CatalogFile::GpuCards(records) => catalog.gpu_cards.extend(records),
                CatalogFile::FontSets(records) => catalog.font_sets.extend(records),
                CatalogFile::VoiceSets(records) => catalog.voice_sets.extend(records),
                CatalogFile::Screens(records) => catalog.screens.extend(records),
                CatalogFile::Codecs(records) => catalog.codecs.extend(records),
                CatalogFile::KeyboardLayouts(records) => catalog.keyboard_layouts.extend(records),
                CatalogFile::Hardware(records) => catalog.hardware.extend(records),
            }
        }
        let sisters = family::sisters(&catalog.gpu_sets, &catalog.gpu_cards);
        catalog.gpu_sets.extend(sisters);
        catalog.check()?;
        Ok(catalog)
    }

    /// This catalogue with more GPU sets and those of their sister cards; a set that is there already stays as it is.
    pub fn with_gpu_sets(&self, more: Vec<GpuSetRecord>) -> Result<Catalog, CatalogError> {
        let mut catalog = self.clone();
        let sisters = family::sisters(&more, &self.gpu_cards);
        for set in more.into_iter().chain(sisters) {
            if find(&catalog.gpu_sets, &set.reference()).is_none() {
                catalog.gpu_sets.push(set);
            }
        }
        catalog.check()?;
        Ok(catalog)
    }

    /// The set of this computer's own card, once it was read.
    pub fn own_gpu(&self) -> Option<&GpuSetRecord> {
        self.gpu(self.own.as_ref()?)
    }

    fn check(&self) -> Result<(), CatalogError> {
        check::records("gpu_sets", &self.gpu_sets)?;
        check::records("gpu_cards", &self.gpu_cards)?;
        check::cards(&self.gpu_cards)?;
        check::records("font_sets", &self.font_sets)?;
        check::records("voice_sets", &self.voice_sets)?;
        check::records("screens", &self.screens)?;
        check::records("codecs", &self.codecs)?;
        check::records("keyboard_layouts", &self.keyboard_layouts)?;
        check::records("hardware", &self.hardware)?;
        check::shares(&self.screens, &self.hardware)?;
        check::font_sets(&self.font_sets)?;
        for set in &self.gpu_sets {
            check::gpu_set(set)?;
        }
        Ok(())
    }

    /// A GPU set.
    pub fn gpu(&self, reference: &CatalogRef) -> Option<&GpuSetRecord> {
        find(&self.gpu_sets, reference)
    }

    /// A voice set.
    pub fn voices(&self, reference: &CatalogRef) -> Option<&VoiceSetRecord> {
        find(&self.voice_sets, reference)
    }

    /// The keyboard layout of `os` for a keyboard (`de-AT`).
    pub fn keyboard(&self, os: OsName, keyboard: &str) -> Option<&KeyboardLayoutRecord> {
        let prefix = format!("{}/", os_key(os));
        self.keyboard_layouts
            .iter()
            .filter(|r| r.id.0.starts_with(&prefix) && r.locales.iter().any(|l| l == keyboard))
            .max_by_key(|r| r.version)
    }

    /// Every keyboard of `os` (of all systems without one), in alphabetical order.
    pub fn keyboards(&self, os: Option<OsName>) -> BTreeSet<&str> {
        let prefix = os.map(|os| format!("{}/", os_key(os)));
        self.keyboard_layouts
            .iter()
            .filter(|r| prefix.as_ref().is_none_or(|p| r.id.0.starts_with(p)))
            .flat_map(|r| r.locales.iter().map(String::as_str))
            .collect()
    }

    /// The font families of a font set, its includes first, without duplicates.
    pub fn font_families(&self, reference: &CatalogRef) -> Option<Vec<String>> {
        let set = find(&self.font_sets, reference)?;
        let mut families: Vec<String> = Vec::new();
        for include in &set.includes {
            let included = self
                .font_sets
                .iter()
                .find(|s| &s.id == include && s.version == 1)?;
            families.extend(included.families.iter().cloned());
        }
        families.extend(set.families.iter().cloned());
        let mut seen = BTreeSet::new();
        families.retain(|f| seen.insert(f.clone()));
        Some(families)
    }
}
