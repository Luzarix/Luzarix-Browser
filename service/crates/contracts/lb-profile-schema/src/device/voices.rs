//! Speech synthesis voices.

use crate::catalog_ref::CatalogRef;

/// A voice set of the catalogue: the voices `speechSynthesis.getVoices()` lists on that OS and language.
pub type VoiceSet = CatalogRef;
