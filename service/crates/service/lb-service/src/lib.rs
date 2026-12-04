//! The core of the service: shared state ([`Service`]), registries ([`registry`]), ownership rules ([`ownership`]) and
//! one handler file per `lba/1` method ([`handlers`]), registered in a [`lb_server::MethodTable`]; engine versions and
//! updates ([`updates`]).

#![forbid(unsafe_code)]

pub mod convert;
pub mod device_defaults;
pub mod errors;
pub mod handlers;
pub mod ownership;
pub mod proxy_url;
pub mod registry;
pub mod runtime;
pub mod service;
pub mod transfer;
pub mod updates;

pub use service::Service;
