//! What the web interface calls (`src/shared/api/`), one module per `lba/1` group. Every command that waits on the
//! service is `async` (never on the UI thread). Argument names are snake_case on both sides.

pub mod about;
pub mod data;
pub mod downloads;
pub mod editor;
pub mod engines;
pub mod extensions;
pub mod fingerprint;
pub mod folders;
pub mod operations;
pub mod pages;
pub mod profile_edit;
pub mod profiles;
pub mod proxies;
pub mod routes;
pub mod service;
pub mod tor;
pub mod transfer;
