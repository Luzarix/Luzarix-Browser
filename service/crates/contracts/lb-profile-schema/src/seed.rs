//! The profile seed: the root of every deterministic noise and identifier salt.

use std::borrow::Cow;
use std::fmt;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

/// 32 random bytes, written as base64 (standard alphabet, padded: 44 characters).
///
/// The engine derives every noise stream and every identifier salt (media device ids and the like) from this value
/// with domain separation, so the same seed gives the same fingerprint on every computer.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Seed([u8; Seed::LEN]);

/// Why a string is not a seed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeedError {
    /// Not base64 of the standard alphabet.
    Encoding,
    /// Decoded to this many bytes instead of [`Seed::LEN`].
    Length(usize),
}

impl Seed {
    /// Length of a seed in bytes.
    pub const LEN: usize = 32;

    /// A seed from raw bytes.
    pub fn from_bytes(bytes: [u8; Self::LEN]) -> Self {
        Self(bytes)
    }

    /// The raw bytes.
    pub fn as_bytes(&self) -> &[u8; Self::LEN] {
        &self.0
    }

    /// The base64 form used in files.
    pub fn to_base64(&self) -> String {
        STANDARD.encode(self.0)
    }

    /// Parses the base64 form used in files.
    pub fn from_base64(text: &str) -> Result<Self, SeedError> {
        let bytes = STANDARD.decode(text).map_err(|_| SeedError::Encoding)?;
        let array: [u8; Self::LEN] = bytes
            .as_slice()
            .try_into()
            .map_err(|_| SeedError::Length(bytes.len()))?;
        Ok(Self(array))
    }
}

impl fmt::Display for SeedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Encoding => write!(f, "the seed is not standard base64"),
            Self::Length(len) => write!(f, "the seed has {len} bytes, expected {}", Seed::LEN),
        }
    }
}

impl std::error::Error for SeedError {}

impl fmt::Debug for Seed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Seed({})", self.to_base64())
    }
}

impl Serialize for Seed {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_base64())
    }
}

impl<'de> Deserialize<'de> for Seed {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::from_base64(&text).map_err(de::Error::custom)
    }
}

impl JsonSchema for Seed {
    fn schema_name() -> Cow<'static, str> {
        "Seed".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "description": "32 random bytes, base64 (standard alphabet, padded).",
            "type": "string",
            "pattern": "^[A-Za-z0-9+/]{43}=$"
        })
    }
}
