//! Record types, one module per kind, and what every record has: id, version, origin.

pub mod cards;
pub mod codecs;
pub mod fonts;
pub mod gpu;
pub mod hardware;
pub mod keyboard;
pub mod screens;
pub mod voices;

use lb_profile_schema::catalog_ref::SetId;
use serde::{Deserialize, Serialize};

/// Where a record's values come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    /// A public source (vendor documentation, aggregated statistics).
    Public,
    /// One of the project's reference devices, through the collector (`tools/collector`).
    OwnerDevice,
    /// Read by the service on the computer it runs on (`reading`, ADR 0017).
    ThisComputer,
    /// Came with a profile from another computer: good for that profile, never offered to others.
    Carried,
    /// Made from records of the kinds above (a sister card of a recorded one, `family`).
    Derived,
    /// Made up for tests; never offered by the generator.
    Test,
}

/// The origin of a record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// Kind of source.
    pub origin: Origin,
    /// URL of a public source, or a description of the device (no personal data).
    pub reference: String,
    /// Date collected, `YYYY-MM-DD`.
    pub collected_at: String,
}

/// What every record has.
pub trait Record {
    /// Its id.
    fn id(&self) -> &SetId;
    /// Its version.
    fn version(&self) -> u32;
    /// Its origin.
    fn source(&self) -> &Source;
}

macro_rules! record {
    ($type:ty) => {
        impl $crate::records::Record for $type {
            fn id(&self) -> &lb_profile_schema::catalog_ref::SetId {
                &self.id
            }
            fn version(&self) -> u32 {
                self.version
            }
            fn source(&self) -> &$crate::records::Source {
                &self.source
            }
        }
    };
}
pub(crate) use record;
