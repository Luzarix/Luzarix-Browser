//! `lbctl permissions ...`: one file per command.

mod set;

use clap::Subcommand;
use serde_json::Value;

/// Site permissions of a running profile.
#[derive(Debug, Subcommand)]
pub(crate) enum PermissionCommand {
    /// Set a permission of an origin.
    Set(set::SetArgs),
}

impl PermissionCommand {
    /// The API method and params.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        match self {
            PermissionCommand::Set(args) => args.request(),
        }
    }
}
