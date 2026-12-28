//! Storage of the service: the data folder ([`layout`]), atomic files ([`atomic_write`]), profiles with an index for
//! fast filtered and paged lists ([`profiles`]), the folders they are kept in ([`folders`]), the proxy list ([`proxies`]),
//! secrets protected for the user ([`secrets`]) and format checks of stored files ([`migrations`]).

#![forbid(unsafe_code)]

pub mod atomic_write;
pub mod error;
pub mod folders;
pub mod layout;
pub mod migrations;
pub mod profiles;
pub mod proxies;
pub mod secrets;

pub use error::StoreError;
pub use layout::StoreLayout;
