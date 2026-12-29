//! `lbctl tor ...`: one file per command.

mod countries;
mod status;

use clap::Subcommand;
use serde_json::Value;

/// Commands of the Tor network.
#[derive(Debug, Subcommand)]
pub(crate) enum TorCommand {
    /// How the program is connected to the Tor network.
    Status(status::StatusArgs),
    /// The countries a profile can leave the Tor network in, and how many exits each has.
    Countries(countries::CountriesArgs),
}

impl TorCommand {
    /// The API method and params.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        match self {
            TorCommand::Status(args) => args.request(),
            TorCommand::Countries(args) => args.request(),
        }
    }
}
