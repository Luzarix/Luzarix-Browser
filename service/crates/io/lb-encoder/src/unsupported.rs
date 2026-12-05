//! Hosts without a video encoder yet (macOS until stage E): opening one fails.

use crate::encoder::{EncodedUnit, EncoderSettings};
use crate::error::EncoderError;

/// No encoder can exist here.
pub(crate) enum Encoder {}

impl Encoder {
    pub(crate) fn open(
        _settings: EncoderSettings,
        _software: bool,
    ) -> Result<Encoder, EncoderError> {
        Err(EncoderError::Unavailable(
            "no video encoder on this host yet (VideoToolbox comes with macOS support)".into(),
        ))
    }

    pub(crate) fn name(&self) -> &str {
        match *self {}
    }

    pub(crate) fn hardware(&self) -> bool {
        match *self {}
    }

    pub(crate) fn encode(
        &mut self,
        _nv12: &[u8],
        _time_us: u64,
        _key: bool,
    ) -> Result<Vec<EncodedUnit>, EncoderError> {
        match *self {}
    }
}
