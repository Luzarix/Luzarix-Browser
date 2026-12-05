//! OS facilities of Luzarix Browser: the only crate (with its `win/` and `mac/` parts) that asks which OS it runs on.
//! Everything above it asks for capabilities ([`capabilities::HostCapabilities`]).
//!
//! - [`detached`]: starting a program that lives on its own (the service started by a client);
//! - [`host`]: facts about this computer for "like this computer" models;
//! - [`paths`]: the data folder and endpoint names;
//! - [`pipe`]: local endpoints open to the current user only (named pipes on Windows, Unix sockets on macOS);
//! - [`process_group`]: a group of processes that ends with its owner (job object / process group);
//! - [`protect`]: data protection bound to the user (DPAPI / Keychain);
//! - [`single_instance`]: one copy of a program per user.
//!
//! Parts marked "Verified on macOS: no" compile for macOS but have not run there yet.

pub mod capabilities;
pub mod detached;
pub mod host;
pub mod paths;
pub mod pipe;
pub mod process_check;
pub mod process_group;
pub mod protect;
pub mod shared;
pub mod single_instance;

#[cfg(windows)]
mod win;
