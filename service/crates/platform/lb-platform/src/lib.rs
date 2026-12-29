//! OS facilities of Luzarix Browser: the only crate (with its `win/` and `mac/` parts) that asks which OS it runs on.
//! Everything above it asks for capabilities ([`capabilities::HostCapabilities`]).
//!
//! - [`crash_report`]: the faulting module and stack of an access violation, on stderr;
//! - [`detached`]: starting a program that lives on its own (the service started by a client);
//! - [`dns_cache`]: whether the system's resolver was asked for a name;
//! - [`host`]: facts about this computer for "like this computer" models;
//! - [`paths`]: the data folder and endpoint names;
//! - [`pipe`]: local endpoints open to the current user only (named pipes on Windows, Unix sockets on macOS);
//! - [`precedence`]: the place of this process among the programs that want a processor;
//! - [`process_group`]: a group of processes that ends with its owner (job object / process group);
//! - [`protect`]: data protection bound to the user (DPAPI / Keychain);
//! - [`session_end`]: the end of the user's session (sign-out, restart), heard before the program is ended;
//! - [`shell`]: what the desktop is told (new icons);
//! - [`single_instance`]: one copy of a program per user;
//! - [`sockets`]: the sockets processes hold, the addresses of this computer, a refusal taken at once, loops that serve
//!   many clients.
//!
//! Parts marked "Verified on macOS: no" compile for macOS but have not run there yet.

pub mod capabilities;
pub mod crash_report;
pub mod detached;
pub mod dns_cache;
pub mod host;
pub mod paths;
pub mod pipe;
pub mod precedence;
pub mod process_check;
pub mod process_group;
pub mod protect;
pub mod session_end;
pub mod shared;
pub mod shell;
pub mod single_instance;
pub mod sockets;

#[cfg(windows)]
mod win;
