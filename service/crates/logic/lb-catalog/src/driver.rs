//! What a graphics driver's control panel can change in Chrome's pictures (ADR 0012).

use crate::collected::gpu_vendor;
use crate::records::gpu::GpuSetRecord;

/// The driver of the set's GPU can force anisotropic filtering on Chrome: NVIDIA's does it in every Direct3D program.
/// For AMD's and Intel's there is no clear evidence, and macOS has no such setting.
pub fn forces_filtering(set: &GpuSetRecord) -> bool {
    set.backend == "d3d11" && gpu_vendor(&set.unmasked_renderer) == "nvidia"
}
