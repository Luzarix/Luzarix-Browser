//! `lbctl profiles ...`: one file per command.

mod create;
mod delete;
mod get;
mod kill;
mod list;
mod start;
mod stop;

use clap::Subcommand;
use serde_json::Value;

/// Profile commands.
#[derive(Debug, Subcommand)]
pub(crate) enum ProfileCommand {
    /// Create a profile (a generated device model).
    Create(create::CreateArgs),
    /// List profiles.
    List(list::ListArgs),
    /// Show a profile.
    Get(get::GetArgs),
    /// Start a profile.
    Start(start::StartArgs),
    /// Stop a profile (data flushed, then the engine exits).
    Stop(stop::StopArgs),
    /// End a profile's engine at once.
    Kill(kill::KillArgs),
    /// Delete a profile and its data.
    Delete(delete::DeleteArgs),
}

impl ProfileCommand {
    /// The API method and params.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        match self {
            ProfileCommand::Create(args) => args.request(),
            ProfileCommand::List(args) => args.request(),
            ProfileCommand::Get(args) => args.request(),
            ProfileCommand::Start(args) => args.request(),
            ProfileCommand::Stop(args) => args.request(),
            ProfileCommand::Kill(args) => args.request(),
            ProfileCommand::Delete(args) => args.request(),
        }
    }
}
