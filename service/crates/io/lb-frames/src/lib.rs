//! Frame rings (`docs/reference/frames.md`): the pictures of a page's window in shared memory, in the layout of the
//! emulator's `lfr/1` so one reader reads both products. [`writer`] publishes frames (the engine's capture, and the
//! fake engine in tests), [`reader`] takes the newest complete one under the slots' sequence locks, [`consumers`]
//! registers readers to be woken. Texture frames follow `lfr` 1.1 (ADR 0001): the fields are here, the textures
//! come with the engine's capture.
//!
//! Shared memory and events come from `lb-platform`; this crate needs no `unsafe`.

#![forbid(unsafe_code)]

pub mod consumers;
pub mod error;
pub mod layout;
pub mod reader;
pub mod writer;

pub use error::FrameError;
pub use layout::{Frame, Rect, TextureBlock};
pub use reader::FrameReader;
pub use writer::{FrameIn, FrameWriter};
