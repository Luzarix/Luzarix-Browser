//! `lbctl dialogs ...`: one file per command.

mod answer;

use clap::Subcommand;
use serde_json::Value;

/// JavaScript dialogs of a page.
#[derive(Debug, Subcommand)]
pub(crate) enum DialogCommand {
    /// Answer the open dialog (dismiss unless `--accept`).
    Answer(answer::AnswerArgs),
}

impl DialogCommand {
    /// The API method and params.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        match self {
            DialogCommand::Answer(args) => args.request(),
        }
    }
}
