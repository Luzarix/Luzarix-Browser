//! The generator of device models (plan §5.3): a plausible combination from the statistics of real Chrome devices
//! (Apify fingerprint-suite, `lb-catalog` `hardware` and `screens`), a GPU set, font and voice sets of the catalogue
//! for the OS and language, a screen and a window, audio and media devices, the seed. The same request and seed
//! always give the same model.
//!
//! - [`random`]: the deterministic draws; [`steps`]: one module per part of the model; [`generate()`]: the whole;
//! - [`distinct()`]: a model without twins among the profiles that are there;
//! - [`like_host()`]: the model of this computer; [`lan_address()`]: a profile's address in its home network.

#![forbid(unsafe_code)]

pub mod distinct;
pub mod error;
pub mod generate;
pub mod lan_address;
pub mod like_host;
pub mod random;
pub mod steps;

pub use distinct::distinct;
pub use error::GenerateError;
pub use generate::{Generated, classes, generate};
pub use lan_address::lan_address;
pub use like_host::like_host;
