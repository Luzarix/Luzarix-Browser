//! Why a ring could not be used.

use std::fmt;
use std::io;

/// A frame ring failure.
#[derive(Debug)]
pub enum FrameError {
    /// The shared memory or an event could not be created or opened.
    Open(io::Error),
    /// The ring is not a frame ring this code reads, or a frame does not fit it.
    Layout(String),
    /// Every consumer entry is taken.
    Full,
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Open(e) => write!(f, "frame ring: {e}"),
            Self::Layout(why) => write!(f, "frame ring: {why}"),
            Self::Full => write!(f, "frame ring: every consumer entry is taken"),
        }
    }
}

impl std::error::Error for FrameError {}
