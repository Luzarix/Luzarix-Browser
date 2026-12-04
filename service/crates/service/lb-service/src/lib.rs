//! The core of the service: shared state ([`Service`]), registries ([`registry`]), ownership rules ([`ownership`]) and
//! one handler file per `lba/1` method ([`handlers`]), registered in a [`lb_server::MethodTable`]; engine versions and
//! updates ([`updates`]).

#![forbid(unsafe_code)]

pub mod convert;
pub mod errors;
pub mod fingerprint;
pub mod handlers;
pub mod ownership;
pub mod proxy_checks;
pub mod proxy_health;
pub mod registry;
pub mod runtime;
pub mod service;
pub mod transfer;
pub mod updates;

pub use lb_upstream::proxy_url;
pub use service::Service;
