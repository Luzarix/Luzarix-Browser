//! Binary results (screenshots, PDF, exports): inline as base64 up to the message limit, or written to a file.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Where a binary result goes.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Delivery {
    /// In the response, base64 (`resource` when it would exceed the 4 MiB message limit).
    #[default]
    Inline,
    /// Written to this file; the response carries the path.
    File(FilePath),
}

/// An absolute path on the computer of the service.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct FilePath(#[schemars(length(min = 1, max = 4096))] pub String);

/// Image format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ImageFormat {
    /// PNG.
    #[default]
    Png,
    /// JPEG.
    Jpeg,
    /// WebP.
    Webp,
}

/// An image result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ImageResult {
    /// Format.
    pub format: ImageFormat,
    /// Width in device pixels.
    pub width: u32,
    /// Height in device pixels.
    pub height: u32,
    /// Base64 data when delivered inline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<String>,
    /// The file when delivered to a file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<FilePath>,
}

/// A file or text result (PDF, cookie export).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BlobResult {
    /// Size in bytes.
    pub size_bytes: u64,
    /// Base64 data (or plain text for text formats) when delivered inline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<String>,
    /// The file when delivered to a file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<FilePath>,
}
