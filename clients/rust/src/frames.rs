//! The pictures of a page: open a delivery with `frames.open`, then read it here ([`FrameReader`] for shared memory,
//! [`SharedTextures`] for GPU textures). Layout and rules: `docs/reference/frames.md`.

/// Reader (and writer) of a frame ring in shared memory.
pub use lb_frames::{Frame, FrameError, FrameReader, Rect, TextureBlock};

/// The shared textures and the fence of a ring whose [`FrameReader::textures`] is set (Windows).
#[cfg(windows)]
pub use lb_encoder::textures::SharedTextures;
