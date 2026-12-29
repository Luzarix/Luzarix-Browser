//! File formats of Luzarix Browser, as types without I/O:
//! - [`cookie_text`]: cookies as JSON or Netscape `cookies.txt` text (`cookies.import`, `cookies.export`);
//! - [`transfer_manifest`]: the manifest of a profile transfer file `.lbprofile` (`lbx/1`,
//!   `docs/reference/transfer.md`);
//! - [`file_map`]: which files of a Chromium profile are data, cache or local (`engine/profile-files.json`);
//! - [`template`]: the fingerprint template string `lbm1:`;
//! - [`engine_manifest`]: the signed release manifest of engine builds (`docs/reference/engines.md`);
//! - [`ring_layout`]: byte offsets of the frame ring (`docs/reference/frames.md`), compatible with `lfr/1`.
//!
//! Schemas: `docs/reference/transfer.schema.json` and `docs/reference/engines.schema.json` ([`schema`]).

#![forbid(unsafe_code)]

pub mod cookie_text;
pub mod engine_manifest;
pub mod file_map;
pub mod ring_layout;
pub mod schema;
pub mod signature;
pub mod template;
pub mod transfer_manifest;

/// Version of the formats that the documents describe.
pub const FORMATS_VERSION: &str = "1.0";
