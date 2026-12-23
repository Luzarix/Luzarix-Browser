//! `lbctl frames ...`: one file per command.

mod close;
mod open;

use clap::Subcommand;
use serde_json::Value;

/// Frame delivery of a page (shared memory ring or GPU texture).
#[derive(Debug, Subcommand)]
pub(crate) enum FramesCommand {
    /// Deliver a page's frames until Ctrl+C; prints the ring's name.
    Open(open::OpenArgs),
    /// Stop a frame delivery.
    Close(close::CloseArgs),
}

impl FramesCommand {
    /// The API method and params.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        match self {
            FramesCommand::Open(args) => args.request(),
            FramesCommand::Close(args) => args.request(),
        }
    }
}
