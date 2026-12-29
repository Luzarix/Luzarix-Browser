//! The program itself, apart from the profiles it manages.
//!
//! - `updates` - newer versions from the project's releases: found, downloaded, installed when the manager closes.
//! - `copy` - whether this copy was installed or unpacked, and whether it is portable.
//! - `unpacked` - the update of a copy no installer knows.
//! - `needs` - what has to be there before the window can open.
//! - `leftovers` - what earlier updates leave behind.
//! - `commands` - what the web interface asks of all this.
//! - `preferences` - what the person chose about them.
//! - `older_service` - the service of the version before gives way to the installed one.
//! - `opened` - transfer files (`.lbprofile`) the system opens with the manager.

pub mod commands;
pub mod copy;
pub mod leftovers;
pub mod needs;
pub mod older_service;
pub mod opened;
pub mod preferences;
pub mod unpacked;
pub mod updates;
