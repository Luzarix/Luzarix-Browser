//! `lbctl pages ...`: one file per command.

mod activate;
mod back;
mod close;
mod forward;
mod list;
mod navigate;
mod open;
mod pdf;
mod reload;
mod resize;
mod screenshot;

use clap::Subcommand;
use serde_json::Value;

/// Page commands of a running profile.
#[derive(Debug, Subcommand)]
pub(crate) enum PageCommand {
    /// List the pages.
    List(list::ListArgs),
    /// Open a page.
    Open(open::OpenArgs),
    /// Close a page.
    Close(close::CloseArgs),
    /// Make a page the active one.
    Activate(activate::ActivateArgs),
    /// Load an address in a page.
    Navigate(navigate::NavigateArgs),
    /// Reload a page.
    Reload(reload::ReloadArgs),
    /// Go back in a page's history.
    Back(back::BackArgs),
    /// Go forward in a page's history.
    Forward(forward::ForwardArgs),
    /// Resize the window (outer size in CSS pixels).
    Resize(resize::ResizeArgs),
    /// Take a screenshot.
    Screenshot(screenshot::ScreenshotArgs),
    /// Print a page to PDF.
    Pdf(pdf::PdfArgs),
}

impl PageCommand {
    /// The API method and params.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        match self {
            PageCommand::List(args) => args.request(),
            PageCommand::Open(args) => args.request(),
            PageCommand::Close(args) => args.request(),
            PageCommand::Activate(args) => args.request(),
            PageCommand::Navigate(args) => args.request(),
            PageCommand::Reload(args) => args.request(),
            PageCommand::Back(args) => args.request(),
            PageCommand::Forward(args) => args.request(),
            PageCommand::Resize(args) => args.request(),
            PageCommand::Screenshot(args) => args.request(),
            PageCommand::Pdf(args) => args.request(),
        }
    }
}
