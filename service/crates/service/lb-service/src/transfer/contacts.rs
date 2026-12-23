//! Contacts of profile transfer (`<data>/contacts.json`): known senders and recipients by recipient code.

use lb_api::methods::transfer::contact::Contact;
use lb_api::methods::transfer::contacts_add::ContactAddParams;
use lb_store::atomic_write::{is_json, read_with_fallback, write_atomic};
use serde::{Deserialize, Serialize};

use crate::errors::{ApiResult, from_store};
use crate::service::Service;

#[derive(Debug, Default, Serialize, Deserialize)]
struct ContactFile {
    contacts: Vec<Contact>,
}

fn path(service: &Service) -> std::path::PathBuf {
    service.layout.root().join("contacts.json")
}

/// Every contact.
pub fn all(service: &Service) -> Vec<Contact> {
    read_with_fallback(&path(service), is_json)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<ContactFile>(&bytes).ok())
        .unwrap_or_default()
        .contacts
}

fn save(service: &Service, contacts: Vec<Contact>) -> ApiResult<()> {
    let bytes = serde_json::to_vec_pretty(&ContactFile { contacts }).unwrap_or_default();
    write_atomic(&path(service), &bytes).map_err(|e| from_store(e.into()))
}

/// Adds or replaces a contact.
pub fn add(
    service: &Service,
    params: ContactAddParams,
    now: lb_profile_schema::Timestamp,
) -> ApiResult<Contact> {
    let mut contacts = all(service);
    contacts.retain(|c| c.recipient_code != params.recipient_code);
    let contact = Contact {
        name: params.name,
        recipient_code: params.recipient_code,
        trusted: params.trusted,
        added_at: now,
    };
    contacts.push(contact.clone());
    save(service, contacts)?;
    Ok(contact)
}

/// Removes a contact; whether it existed.
pub fn remove(service: &Service, code: &str) -> ApiResult<bool> {
    let mut contacts = all(service);
    let before = contacts.len();
    contacts.retain(|c| c.recipient_code.0 != code);
    let removed = contacts.len() != before;
    save(service, contacts)?;
    Ok(removed)
}

/// The contact with this recipient code.
pub fn find(service: &Service, code: &str) -> Option<Contact> {
    all(service)
        .into_iter()
        .find(|c| c.recipient_code.0 == code)
}
