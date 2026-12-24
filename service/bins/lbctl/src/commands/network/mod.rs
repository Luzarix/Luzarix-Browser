//! `lbctl network ...`: one file per command.

mod log;
mod rules;

use clap::Subcommand;
use serde_json::Value;

/// Requests of a running profile.
#[derive(Debug, Subcommand)]
pub(crate) enum NetworkCommand {
    /// Print the finished requests of the profile's pages and workers until Ctrl+C.
    Log(log::LogArgs),
    /// Set the request rules: what they leave out goes away.
    Rules(rules::RulesArgs),
}

impl NetworkCommand {
    /// The API method and params.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        match self {
            NetworkCommand::Log(args) => args.request(),
            NetworkCommand::Rules(args) => args.request(),
        }
    }
}
