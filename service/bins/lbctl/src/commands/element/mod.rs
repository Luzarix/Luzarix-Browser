//! `lbctl element ...`: actions on an element of a page (native input); one file per command.

mod click;
mod focus;
mod hover;
mod screenshot;
mod scroll;
mod select;
mod type_text;
mod upload;

use clap::Subcommand;
use serde_json::Value;

use crate::commands::without_nulls;

/// Elements of a page, named by a node reference or a query.
#[derive(Debug, Subcommand)]
pub(crate) enum ElementCommand {
    /// Click the element.
    Click(click::ClickArgs),
    /// Type text into the element.
    Type(type_text::TypeArgs),
    /// Choose options of a `<select>`.
    Select(select::SelectArgs),
    /// Move the pointer onto the element.
    Hover(hover::HoverArgs),
    /// Give the element keyboard focus.
    Focus(focus::FocusArgs),
    /// Scroll the element into view.
    Scroll(scroll::ScrollArgs),
    /// Set the files of a file input.
    Upload(upload::UploadArgs),
    /// An image of the element.
    Screenshot(screenshot::ScreenshotArgs),
}

impl ElementCommand {
    /// The API method and params.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        match self {
            ElementCommand::Click(args) => args.request(),
            ElementCommand::Type(args) => args.request(),
            ElementCommand::Select(args) => args.request(),
            ElementCommand::Hover(args) => args.request(),
            ElementCommand::Focus(args) => args.request(),
            ElementCommand::Scroll(args) => args.request(),
            ElementCommand::Upload(args) => args.request(),
            ElementCommand::Screenshot(args) => args.request(),
        }
    }
}

/// The element target with the command's own members, options not given left out.
fn with(mut target: Value, extra: Value) -> Value {
    if let (Some(object), Some(more)) = (target.as_object_mut(), extra.as_object()) {
        object.extend(more.clone());
    }
    without_nulls(target)
}
