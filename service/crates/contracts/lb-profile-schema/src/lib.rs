//! `lbp/1` — the profile and device model contract of Luzarix Browser.
//!
//! A profile (`profile.json`, [`Profile`]) holds the device model, the seed and the settings of one browser
//! profile; its state (`state.json`, [`ProfileState`]) holds the values the service resolved for it; the validator
//! reports its findings as a [`ValidationReport`]. These types are the contract: the JSON Schema
//! `docs/reference/profile.schema.json` is generated from them ([`profile_schema`]) and every reader and writer of profile files
//! uses them. The crate has no I/O and no logic beyond (de)serialisation.
//!
//! Format rules a type cannot express (number ranges, string patterns) live in the schema; readers validate a file
//! against the schema before they trust it.

#![forbid(unsafe_code)]

pub mod auto_value;
pub mod automation;
pub mod behavior;
pub mod catalog_ref;
pub mod device;
pub mod diagnostics;
pub mod engine_version;
pub mod exit_system;
pub mod geolocation;
pub mod locale;
pub mod network;
pub mod noise;
pub mod profile;
pub mod resolved;
pub mod schema;
pub mod seed;
pub mod start;
pub mod state;
pub mod timestamp;
pub mod validation;

pub use auto_value::{Auto, AutoOr};
pub use catalog_ref::CatalogRef;
pub use device::Device;
pub use engine_version::EngineVersion;
pub use profile::{Profile, ProfileId};
pub use schema::{profile_schema, profile_schema_text};
pub use seed::Seed;
pub use state::ProfileState;
pub use timestamp::Timestamp;
pub use validation::ValidationReport;

/// Version of the contract that `docs/reference/profile.md` describes (major `1` is the `lbp/1` in the file tag).
pub const CONTRACT_VERSION: &str = "1.0";
