//! `transfer`: the keys and contacts of profile transfer.

pub mod contact;
pub mod contacts_add;
pub mod contacts_list;
pub mod contacts_remove;
pub mod identity;

use lb_rpc::CatalogEntry;

/// Methods of the group, in the order of `docs/reference/api.md`.
pub const METHODS: &[CatalogEntry] = &[
    CatalogEntry::method::<identity::TransferIdentity>(),
    CatalogEntry::method::<contacts_list::TransferContactsList>(),
    CatalogEntry::method::<contacts_add::TransferContactsAdd>(),
    CatalogEntry::method::<contacts_remove::TransferContactsRemove>(),
];
