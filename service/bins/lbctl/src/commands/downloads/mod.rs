//! `lbctl downloads ...`: one file per command.

mod cancel;
mod list;
mod set_dir;

use clap::Subcommand;
use serde_json::Value;

/// Downloads of a running profile.
#[derive(Debug, Subcommand)]
pub(crate) enum DownloadCommand {
    /// List the downloads.
    List(list::ListArgs),
    /// Save downloads into this folder.
    SetDir(set_dir::SetDirArgs),
    /// Cancel a download.
    Cancel(cancel::CancelArgs),
}

impl DownloadCommand {
    /// The API method and params.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        match self {
            DownloadCommand::List(args) => args.request(),
            DownloadCommand::SetDir(args) => args.request(),
            DownloadCommand::Cancel(args) => args.request(),
        }
    }
}
