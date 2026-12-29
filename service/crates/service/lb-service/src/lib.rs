//! The core of the service: shared state ([`Service`]), registries ([`registry`]), ownership rules ([`ownership`]) and
//! one handler file per `lba/1` method ([`handlers`]), registered in a [`lb_server::MethodTable`]; engine versions and
//! updates ([`updates`]); access over the network ([`remote_access`]); Google's Widevine module ([`widevine`]),
//! Chrome's on-device translation ([`translation_models`]) and the lists every Chrome gets between its versions
//! ([`chrome_lists`]) for the engines, and the extension every Chrome has ([`default_extension`]) for the profiles; the
//! device catalogue ([`device_catalog`]) with the graphics card of this computer ([`own_gpu`]); the GeoIP database on
//! disk ([`geoip`]); the connection to the Tor network, told to the clients ([`tor`]).

#![forbid(unsafe_code)]

pub mod chrome_lists;
pub mod components;
pub mod convert;
pub mod default_extension;
pub mod device_catalog;
pub mod errors;
mod extensions;
pub mod fingerprint;
mod folders;
pub mod geoip;
pub mod handlers;
pub mod holds;
mod leaks;
mod names;
pub mod own_gpu;
pub mod ownership;
pub mod proxy_checks;
pub mod proxy_health;
pub mod registry;
pub mod remote_access;
pub mod runtime;
pub mod service;
pub mod tor;
pub mod transfer;
pub mod translation_models;
pub mod updates;
pub mod widevine;

pub use lb_upstream::proxy_url;
pub use service::Service;
