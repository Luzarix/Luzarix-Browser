//! `lbctl stream ...`: one file per command.

mod start;
mod stop;

use clap::Subcommand;
use serde_json::Value;

/// Video streams of a page.
#[derive(Debug, Subcommand)]
pub(crate) enum StreamCommand {
    /// Start an H.264 stream; prints its WebSocket URL.
    Start(start::StartArgs),
    /// Stop a stream.
    Stop(stop::StopArgs),
}

impl StreamCommand {
    /// The API method and params.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        match self {
            StreamCommand::Start(args) => args.request(),
            StreamCommand::Stop(args) => args.request(),
        }
    }
}
