//! Commands: `commands/<group>/<command>.rs`, each building one API request.

mod clipboard;
mod dialogs;
mod downloads;
mod element;
mod engines;
mod extensions;
mod fingerprint;
mod folders;
mod frames;
mod input;
mod locator;
mod network;
mod pages;
mod permissions;
mod profiles;
mod proxies;
mod service;
mod stream;
mod tor;
mod tracer;
mod transfer;

use clap::Subcommand;
use serde_json::Value;

/// A command group.
#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Engine commands.
    #[command(subcommand)]
    Engines(engines::EngineCommand),
    /// Extensions of a profile, running or stopped.
    #[command(subcommand)]
    Extensions(extensions::ExtensionCommand),
    /// Device models: generate, validate, catalogue.
    #[command(subcommand)]
    Fingerprint(fingerprint::FingerprintCommand),
    /// Folders of the profiles.
    #[command(subcommand)]
    Folders(folders::FolderCommand),
    /// Profile commands.
    #[command(subcommand)]
    Profiles(profiles::ProfileCommand),
    /// Proxy commands.
    #[command(subcommand)]
    Proxies(proxies::ProxyCommand),
    /// The Tor network: how the program is connected to it, the countries to leave it in.
    #[command(subcommand)]
    Tor(tor::TorCommand),
    /// Service commands.
    #[command(subcommand)]
    Service(service::ServiceCommand),
    /// Profile transfer: recipient code and contacts.
    #[command(subcommand)]
    Transfer(transfer::TransferCommand),
    /// Pages of a running profile.
    #[command(subcommand)]
    Pages(pages::PageCommand),
    /// Input to a page: click, key, text, wheel, move-to.
    #[command(subcommand)]
    Input(input::InputCommand),
    /// The clipboard of a running profile.
    #[command(subcommand)]
    Clipboard(clipboard::ClipboardCommand),
    /// Frame delivery of a page.
    #[command(subcommand)]
    Frames(frames::FramesCommand),
    /// Video streams of a page.
    #[command(subcommand)]
    Stream(stream::StreamCommand),
    /// JavaScript dialogs of a page.
    #[command(subcommand)]
    Dialogs(dialogs::DialogCommand),
    /// Downloads of a running profile.
    #[command(subcommand)]
    Downloads(downloads::DownloadCommand),
    /// Site permissions of a running profile.
    #[command(subcommand)]
    Permissions(permissions::PermissionCommand),
    /// Requests of a running profile: follow them, block them, change their headers.
    #[command(subcommand)]
    Network(network::NetworkCommand),
    #[command(subcommand)]
    Tracer(tracer::TracerCommand),
    #[command(subcommand)]
    Element(element::ElementCommand),
}

impl Command {
    /// Whether the command goes on until the profile it starts runs.
    pub(crate) fn waits(&self) -> bool {
        matches!(self, Command::Profiles(profiles::ProfileCommand::Start(args)) if args.wait)
    }

    /// The API method and params of the command.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        match self {
            Command::Engines(command) => command.request(),
            Command::Extensions(command) => command.request(),
            Command::Fingerprint(command) => command.request(),
            Command::Folders(command) => command.request(),
            Command::Profiles(command) => command.request(),
            Command::Proxies(command) => command.request(),
            Command::Tor(command) => command.request(),
            Command::Service(command) => command.request(),
            Command::Transfer(command) => command.request(),
            Command::Pages(command) => command.request(),
            Command::Input(command) => command.request(),
            Command::Clipboard(command) => command.request(),
            Command::Frames(command) => command.request(),
            Command::Stream(command) => command.request(),
            Command::Dialogs(command) => command.request(),
            Command::Downloads(command) => command.request(),
            Command::Permissions(command) => command.request(),
            Command::Network(command) => command.request(),
            Command::Tracer(command) => command.request(),
            Command::Element(command) => command.request(),
        }
    }
}

/// Drops `null` members (options not given on the command line), at every depth.
pub(crate) fn without_nulls(mut value: Value) -> Value {
    if let Some(object) = value.as_object_mut() {
        object.retain(|_, member| !member.is_null());
        for member in object.values_mut() {
            *member = without_nulls(member.take());
        }
    }
    value
}

/// An absolute form of a path given on the command line (the service may run in another folder).
pub(crate) fn absolute(path: &str) -> String {
    std::path::absolute(path)
        .map_or_else(|_| path.to_string(), |p| p.to_string_lossy().into_owned())
}
