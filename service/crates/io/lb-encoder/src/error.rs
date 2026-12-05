//! Why a stream could not be encoded.

use std::fmt;

use lb_frames::FrameError;

/// An encoder or stream failure.
#[derive(Debug)]
pub enum EncoderError {
    /// No encoder for this codec on this host.
    Unavailable(String),
    /// The encoder refused a call (the Media Foundation call and its error).
    Media(String),
    /// The ring could not be read.
    Frames(FrameError),
}

impl fmt::Display for EncoderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable(why) => write!(f, "video encoder: {why}"),
            Self::Media(why) => write!(f, "video encoder: {why}"),
            Self::Frames(e) => write!(f, "video stream: {e}"),
        }
    }
}

impl std::error::Error for EncoderError {}

impl From<FrameError> for EncoderError {
    fn from(e: FrameError) -> EncoderError {
        EncoderError::Frames(e)
    }
}
