//! The program itself, apart from the profiles it manages.
//!
//! - `updates` - newer versions from the project's releases: found, downloaded, installed when the manager closes.
//! - `leftovers` - what earlier updates leave behind.
//! - `commands` - what the web interface asks of all this.
//! - `preferences` - what the person chose about them.
//! - `older_service` - the service of the version before gives way to the installed one.
//! - `opened` - transfer files (`.lbprofile`) the system opens with the manager.

pub mod commands;
pub mod leftovers;
pub mod older_service;
pub mod opened;
pub mod preferences;
pub mod updates;
