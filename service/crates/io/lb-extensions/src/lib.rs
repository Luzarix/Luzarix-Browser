//! Extension packages for profiles (ADR 0013).
//!
//! A package comes from an unpacked folder ([`folder`]), a `.crx` file ([`crx`]: format CRX3, signatures checked) or a
//! `.zip` file ([`archive`]). Whatever its source, it is taken apart by the same rules ([`tree`]), its manifest is read
//! ([`manifest`]) and its files are kept once in the [`library`]. A profile gets a copy with an id of its own when the
//! package brings none ([`identity`]). [`installed`] reads what a closed profile has; [`pending`] keeps what was
//! changed about it until its next start; [`inherit`] gives a new profile the extensions of another one.

#![forbid(unsafe_code)]

pub mod archive;
pub mod crx;
mod der;
pub mod error;
pub mod folder;
pub mod icon;
pub mod identity;
pub mod inherit;
pub mod installed;
pub mod library;
pub mod manifest;
mod messages;
pub mod pending;
mod protobuf;
pub mod tree;

pub use error::{ExtensionError, ExtensionProblem, ExtensionResult};
pub use library::{Library, Package};
