//! `lbctl tracer ...`: the page model (`docs/reference/tracer.md`); one file per command.

mod at;
mod diff;
mod query;
mod snapshot;

use clap::Subcommand;
use serde_json::Value;

/// The page model of a page.
#[derive(Debug, Subcommand)]
pub(crate) enum TracerCommand {
    /// The page model (JSON, or the compact text with `--text`).
    Snapshot(snapshot::SnapshotArgs),
    /// Nodes a query finds, through every frame and shadow tree.
    Query(query::QueryCommandArgs),
    /// The topmost node at a viewport point.
    At(at::AtArgs),
    /// Changes of the model since a revision.
    Diff(diff::DiffArgs),
}

impl TracerCommand {
    /// The API method and params.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        match self {
            TracerCommand::Snapshot(args) => args.request(),
            TracerCommand::Query(args) => args.request(),
            TracerCommand::At(args) => args.request(),
            TracerCommand::Diff(args) => args.request(),
        }
    }
}
