//! Graphics adapter.

use crate::catalog_ref::CatalogRef;

/// A GPU set of the catalogue: vendor and renderer strings in the ANGLE format of the OS, every WebGL parameter and
/// extension, shader precisions, WebGPU adapter info, features and limits, and the media capabilities of that GPU.
pub type GpuSet = CatalogRef;
