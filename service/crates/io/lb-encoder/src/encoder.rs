//! The video encoder of this host: Media Foundation on Windows; other hosts have none until stage E (VideoToolbox).

#[cfg(windows)]
use crate::media_foundation as sys;
#[cfg(not(windows))]
use crate::unsupported as sys;

use crate::error::EncoderError;

/// Forces the software encoder when set to `software` (tests, a broken driver).
pub const ENCODER_OVERRIDE: &str = "LB_H264_ENCODER";

/// An encoded access unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodedUnit {
    /// Annex-B bytes; the parameter sets come before every key frame.
    pub data: Vec<u8>,
    /// Presentation time of the frame, µs.
    pub time_us: u64,
    /// An IDR picture: a decoder can start here.
    pub key: bool,
}

/// What an encoder is opened for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncoderSettings {
    /// Pixels (even).
    pub width: u32,
    /// Pixels (even).
    pub height: u32,
    /// Frames per second.
    pub fps: u32,
    /// Bits per second (constant bit rate).
    pub bitrate: u32,
    /// A key frame every this many frames.
    pub gop: u32,
}

impl EncoderSettings {
    /// Settings for `width` × `height` at `fps`: 0.1 bit per pixel and frame within 0.5–20 Mbit/s (1080p at 30 fps:
    /// 6.2 Mbit/s), a key frame every 4 seconds.
    pub fn for_size(width: u32, height: u32, fps: u32) -> EncoderSettings {
        let fps = fps.max(1);
        let bits = u64::from(width) * u64::from(height) * u64::from(fps) / 10;
        EncoderSettings {
            width,
            height,
            fps,
            bitrate: bits.clamp(500_000, 20_000_000) as u32,
            gop: fps * 4,
        }
    }
}

/// An open encoder.
pub struct VideoEncoder {
    inner: sys::Encoder,
}

impl std::fmt::Debug for VideoEncoder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VideoEncoder")
            .field("name", &self.name())
            .field("hardware", &self.hardware())
            .finish()
    }
}

impl VideoEncoder {
    /// Opens an H.264 encoder: a hardware one when the host has one that accepts the settings, else the software one
    /// (always the software one with [`ENCODER_OVERRIDE`] = `software`).
    pub fn open(settings: EncoderSettings) -> Result<VideoEncoder, EncoderError> {
        let software = std::env::var(ENCODER_OVERRIDE).is_ok_and(|value| value == "software");
        VideoEncoder::open_choice(settings, software)
    }

    /// Opens the software encoder.
    pub fn open_software(settings: EncoderSettings) -> Result<VideoEncoder, EncoderError> {
        VideoEncoder::open_choice(settings, true)
    }

    fn open_choice(
        settings: EncoderSettings,
        software: bool,
    ) -> Result<VideoEncoder, EncoderError> {
        let (width, height) = (settings.width, settings.height);
        if width == 0 || height == 0 || !width.is_multiple_of(2) || !height.is_multiple_of(2) {
            return Err(EncoderError::Media(format!(
                "frame size {width}x{height} is not even"
            )));
        }
        Ok(VideoEncoder {
            inner: sys::Encoder::open(settings, software)?,
        })
    }

    /// The encoder's name (`NVIDIA H.264 Encoder MFT`, `H264 Encoder MFT`, …).
    pub fn name(&self) -> &str {
        self.inner.name()
    }

    /// Whether it is a hardware encoder.
    pub fn hardware(&self) -> bool {
        self.inner.hardware()
    }

    /// Encodes one NV12 frame of the settings' size, shown at `time_us`; a key frame when `key`. Returns the access
    /// units ready so far: a hardware encoder may give a frame's unit with a later call.
    pub fn encode(
        &mut self,
        nv12: &[u8],
        time_us: u64,
        key: bool,
    ) -> Result<Vec<EncodedUnit>, EncoderError> {
        self.inner.encode(nv12, time_us, key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bit_rate_follows_the_size_within_limits() {
        let full_hd = EncoderSettings::for_size(1920, 1080, 30);
        assert_eq!((full_hd.bitrate, full_hd.gop), (6_220_800, 120));
        assert_eq!(EncoderSettings::for_size(64, 64, 30).bitrate, 500_000);
        assert_eq!(
            EncoderSettings::for_size(7680, 4320, 120).bitrate,
            20_000_000
        );
    }

    #[test]
    fn odd_sizes_are_refused() {
        let settings = EncoderSettings::for_size(641, 480, 30);
        assert!(matches!(
            VideoEncoder::open(settings),
            Err(EncoderError::Media(_))
        ));
    }
}
