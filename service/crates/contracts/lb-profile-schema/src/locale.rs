//! Languages, time zone and geolocation.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::auto_value::AutoOr;
use crate::geolocation::Geolocation;

/// Locale of the profile. `"auto"` values follow the country of the proxy's exit IP; the service resolves them at
/// the first start, pins them in `state.json` and changes them only when the exit country changes (with a warning).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Locale {
    /// `navigator.languages`, `Accept-Language` and the default `Intl` locale (the first entry).
    #[serde(default)]
    pub languages: AutoOr<LanguageList>,
    /// Time zone of `Date` and `Intl`.
    #[serde(default)]
    pub timezone: AutoOr<TimeZoneName>,
    /// Position reported by the Geolocation API.
    #[serde(default)]
    pub geolocation: Geolocation,
}

/// An ordered list of 1–10 languages, most preferred first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct LanguageList(#[schemars(length(min = 1, max = 10))] pub Vec<LanguageTag>);

/// A BCP 47 language tag of the forms Chrome uses: `en`, `en-US`, `zh-Hant-TW`, `es-419`.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct LanguageTag(
    #[schemars(regex(pattern = r"^[a-z]{2,3}(-[A-Z][a-z]{3})?(-([A-Z]{2}|[0-9]{3}))?$"))] pub String,
);

/// An IANA time zone name (`Europe/Berlin`, `America/Argentina/Buenos_Aires`) or `UTC`.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct TimeZoneName(
    #[schemars(regex(pattern = r"^(UTC|[A-Z][A-Za-z_-]+(/[A-Z0-9][A-Za-z0-9_+-]*){1,2})$"))]
    pub  String,
);

/// An ISO 3166-1 alpha-2 country code in upper case (`DE`).
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct CountryCode(#[schemars(regex(pattern = r"^[A-Z]{2}$"))] pub String);
