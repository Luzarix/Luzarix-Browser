//! `lbctl profiles ...`: one file per command.

mod cdp;
mod change_exit;
mod check_leaks;
mod create;
mod delete;
mod export;
mod export_preview;
mod get;
mod import;
mod import_preview;
mod kill;
mod list;
mod reclaim;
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
    /// The address for Playwright, Puppeteer and other clients of the Chrome DevTools Protocol.
    Cdp(cdp::CdpArgs),
    /// Another address for a running profile that goes through Tor.
    ChangeExit(change_exit::ChangeExitArgs),
    /// Look for ways past the route of a running profile.
    CheckLeaks(check_leaks::CheckLeaksArgs),
    /// Delete a profile and its data.
    Delete(delete::DeleteArgs),
    /// Sizes of what an export would take, by part and by site.
    ExportPreview(export_preview::ExportPreviewArgs),
    /// Write stopped profiles to one encrypted, signed `.lbprofile` file.
    Export(export::ExportArgs),
    /// Open and check a `.lbprofile` file without importing it.
    ImportPreview(import_preview::ImportPreviewArgs),
    /// Import a `.lbprofile` file.
    Import(import::ImportArgs),
    /// Take back a profile handed over to another user.
    Reclaim(reclaim::ReclaimArgs),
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
            ProfileCommand::Cdp(args) => args.request(),
            ProfileCommand::ChangeExit(args) => args.request(),
            ProfileCommand::CheckLeaks(args) => args.request(),
            ProfileCommand::Delete(args) => args.request(),
            ProfileCommand::Export(args) => args.request(),
            ProfileCommand::ExportPreview(args) => args.request(),
            ProfileCommand::ImportPreview(args) => args.request(),
            ProfileCommand::Import(args) => args.request(),
            ProfileCommand::Reclaim(args) => args.request(),
        }
    }
}
