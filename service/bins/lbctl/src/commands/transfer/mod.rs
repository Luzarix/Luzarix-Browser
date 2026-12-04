//! `lbctl transfer ...`: one file per command.

mod contacts_add;
mod contacts_list;
mod contacts_remove;
mod identity;

use clap::Subcommand;
use serde_json::Value;

/// Transfer commands.
#[derive(Debug, Subcommand)]
pub(crate) enum TransferCommand {
    /// This manager's recipient code.
    Identity(identity::IdentityArgs),
    /// Known senders and recipients.
    Contacts(contacts_list::ContactsListArgs),
    /// Add or replace a contact.
    AddContact(contacts_add::ContactsAddArgs),
    /// Remove a contact.
    RemoveContact(contacts_remove::ContactsRemoveArgs),
}

impl TransferCommand {
    /// The API method and params.
    pub(crate) fn request(&self) -> (&'static str, Value) {
        match self {
            TransferCommand::Identity(args) => args.request(),
            TransferCommand::Contacts(args) => args.request(),
            TransferCommand::AddContact(args) => args.request(),
            TransferCommand::RemoveContact(args) => args.request(),
        }
    }
}
