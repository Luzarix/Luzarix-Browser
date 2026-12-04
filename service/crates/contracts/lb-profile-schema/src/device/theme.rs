//! Colour scheme and accessibility preferences.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The preferences the media queries `prefers-*`, `forced-colors` and `inverted-colors` report.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    /// `prefers-color-scheme`.
    #[serde(default)]
    pub color_scheme: ColorScheme,
    /// `prefers-reduced-motion: reduce`.
    #[serde(default)]
    pub reduced_motion: bool,
    /// `prefers-contrast`.
    #[serde(default)]
    pub contrast: Contrast,
    /// `forced-colors: active`.
    #[serde(default)]
    pub forced_colors: bool,
    /// `inverted-colors: inverted`.
    #[serde(default)]
    pub inverted_colors: bool,
}

/// Colour scheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ColorScheme {
    /// Light.
    #[default]
    Light,
    /// Dark.
    Dark,
}

/// Contrast preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Contrast {
    /// `no-preference`.
    #[default]
    NoPreference,
    /// `more`.
    More,
    /// `less`.
    Less,
}
