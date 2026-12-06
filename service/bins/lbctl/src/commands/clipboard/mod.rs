//! `lbctl clipboard ...`: one file per command.

mod get;
mod set;

use clap::Subcommand;
use serde_json::Value;

/// The clipboard of a running profile.
#[derive(Debug, Subcommand)]
pub(crate) enum ClipboardCommand {
    /// Print the clipboard.
    Get(get::GetArgs),
    /// Put text into the clipboard.
    Set(set::SetArgs),
}

impl ClipboardCommand {
    /// The API method and params.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        match self {
            ClipboardCommand::Get(args) => args.request(),
            ClipboardCommand::Set(args) => args.request(),
        }
    }
}
