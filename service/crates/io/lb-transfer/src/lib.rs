//! Profile transfer files `.lbprofile` (`lbx/1`, `docs/reference/transfer.md`): `age( zstd( tar ) )` with a signed
//! manifest.
//!
//! - [`identity`]: the transfer key of a manager — one Ed25519 seed that signs and, as X25519, receives
//!   (recipient code `lbr1…`);
//! - [`crypto`]: age encryption to recipients or a passphrase; manifest signatures;
//! - [`compress`]: zstd; [`compact`]: SQLite copies without free pages (`VACUUM INTO`);
//! - [`file_map`]: which files of a profile are data, cache or local;
//! - [`export`]: stopped profiles → one file; [`import`]: a file from someone else's hands, checked before anything is
//!   written ([`limits`], paths, sizes, hashes) and unpacked into a staging folder;
//! - [`continuity`]: the digest of a transferred profile compared at the recipient's first start;
//! - [`template`]: the fingerprint template string `lbm1:`.

#![forbid(unsafe_code)]

pub mod compact;
pub mod compress;
pub mod continuity;
pub mod crypto;
pub mod error;
pub mod export;
pub mod file_map;
pub mod identity;
pub mod import;
pub mod limits;
pub mod machine_state;
pub mod paths;
mod progress;
pub mod template;

pub use error::{TransferError, TransferProblem};
pub use identity::TransferIdentity;
