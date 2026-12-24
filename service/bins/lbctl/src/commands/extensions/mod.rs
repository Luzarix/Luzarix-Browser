//! `lbctl extensions ...`: one file per command.

mod install;
mod library;
mod library_remove;
mod list;
mod remove;
mod update;

use clap::Subcommand;
use serde_json::Value;

/// Extensions of a profile, running or stopped.
#[derive(Debug, Subcommand)]
pub(crate) enum ExtensionCommand {
    /// List the installed extensions.
    List(list::ListArgs),
    /// Install an extension from a folder, a file or the library.
    Install(install::InstallArgs),
    /// Switch an extension on or off, pin or unpin its button.
    Update(update::UpdateArgs),
    /// Remove an extension and its data.
    Remove(remove::RemoveArgs),
    /// List the packages that were installed from files before.
    Library(library::LibraryArgs),
    /// Forget a package; profiles keep their extensions.
    LibraryRemove(library_remove::LibraryRemoveArgs),
}

impl ExtensionCommand {
    /// The API method and params.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        match self {
            ExtensionCommand::List(args) => args.request(),
            ExtensionCommand::Install(args) => args.request(),
            ExtensionCommand::Update(args) => args.request(),
            ExtensionCommand::Remove(args) => args.request(),
            ExtensionCommand::Library(args) => args.request(),
            ExtensionCommand::LibraryRemove(args) => args.request(),
        }
    }
}
