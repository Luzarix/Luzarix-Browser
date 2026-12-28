//! `lbctl folders ...`: one file per command.

mod color;
mod create;
mod delete;
mod list;
mod rename;

use clap::Subcommand;
use serde_json::Value;

/// Folder commands.
#[derive(Debug, Subcommand)]
pub(crate) enum FolderCommand {
    /// Every folder, the empty ones too.
    List(list::ListArgs),
    /// Make a folder.
    Create(create::CreateArgs),
    /// Give a folder another name, for all of its profiles.
    Rename(rename::RenameArgs),
    /// Give a folder a colour mark, or take it away.
    Color(color::ColorArgs),
    /// Remove a folder; its profiles stay.
    Delete(delete::DeleteArgs),
}

impl FolderCommand {
    /// The API method and params.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        match self {
            FolderCommand::List(args) => args.request(),
            FolderCommand::Create(args) => args.request(),
            FolderCommand::Rename(args) => args.request(),
            FolderCommand::Color(args) => args.request(),
            FolderCommand::Delete(args) => args.request(),
        }
    }
}
