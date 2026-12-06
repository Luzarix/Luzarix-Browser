//! `lbctl input ...`: one file per command.

mod click;
mod key;
mod move_to;
mod text;
mod wheel;

use clap::Subcommand;
use serde_json::Value;

/// Input to a page of a running profile.
#[derive(Debug, Subcommand)]
pub(crate) enum InputCommand {
    /// Click at a point (after a natural move unless `--raw`).
    Click(click::ClickArgs),
    /// Press and release a key (`Enter`, `a`, `ArrowLeft`).
    Key(key::KeyArgs),
    /// Type text (key by key with natural timing unless `--direct`).
    Text(text::TextArgs),
    /// Scroll by a number of pixels (negative: up).
    Wheel(wheel::WheelArgs),
    /// Move the pointer to a point.
    MoveTo(move_to::MoveToArgs),
}

impl InputCommand {
    /// The API method and params.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        match self {
            InputCommand::Click(args) => args.request(),
            InputCommand::Key(args) => args.request(),
            InputCommand::Text(args) => args.request(),
            InputCommand::Wheel(args) => args.request(),
            InputCommand::MoveTo(args) => args.request(),
        }
    }
}
