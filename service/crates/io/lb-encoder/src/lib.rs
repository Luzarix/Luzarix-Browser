//! The video stream of a page (`docs/reference/frames.md`, "Video stream"): the frames of a ring encoded by the host's video
//! encoder into H.264 access units for WebCodecs. Windows: Media Foundation — a hardware encoder (NVENC, AMF,
//! Quick Sync) when there is one, the software encoder otherwise; other hosts have none yet.
//!
//! [`pump`] reads a ring at the stream's frame rate and hands [`packetizer`] messages to a sink, [`convert`] turns
//! the ring's BGRX into the encoder's NV12, [`annexb`] reads the encoder's output. `unsafe` is limited to the COM
//! calls of `media_foundation` and `textures` (the ring's GPU textures, Windows), each block with its reason.

pub mod annexb;
pub mod convert;
pub mod encoder;
pub mod error;
#[cfg(windows)]
mod media_foundation;
pub mod packetizer;
mod priority;
pub mod pump;
#[cfg(windows)]
pub mod textures;
#[cfg(not(windows))]
mod unsupported;

pub use encoder::{EncodedUnit, EncoderSettings, VideoEncoder};
pub use error::EncoderError;
pub use packetizer::{StreamConfig, StreamMessage};
pub use pump::{PumpSettings, StreamPump, Totals};
