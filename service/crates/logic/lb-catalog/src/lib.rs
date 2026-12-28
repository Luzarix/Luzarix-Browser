//! The device catalogue: sets a device model refers to by id and version (`CatalogRef`), so a catalogue update never
//! changes the fingerprint of an existing profile. Every record names its origin (a public source, one of the
//! reference devices, or a test) and the date it was collected; data lives in `data/<kind>/*.json`
//! (`lb-catalog/1`) and is built into the crate ([`builtin`]).
//!
//! - [`records`]: the record types of each kind;
//! - [`load`]: reading files; [`check`]: what every record must satisfy;
//! - [`collected`]: records from a collector result (`tools/collector/`);
//! - [`family`]: sets of the other cards of a recorded card's architecture; [`host_gpu`]: a set against this
//!   computer's;
//! - [`reading`]: the set of the card in the computer the service runs on;
//! - [`chip`]: what this computer tells about its own card;
//! - [`driver`]: what a graphics driver's control panel can change;
//! - [`Catalog`]: lookups by reference, font sets resolved through their includes.

#![forbid(unsafe_code)]

pub mod builtin;
pub mod catalog;
pub mod check;
pub mod chip;
pub mod collected;
pub mod driver;
pub mod family;
pub mod host_gpu;
pub mod load;
mod names;
pub mod reading;
pub mod records;

pub use catalog::Catalog;
pub use load::{CatalogError, CatalogFile};
