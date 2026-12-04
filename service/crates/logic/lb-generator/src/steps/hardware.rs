//! Cores and memory from the statistics of real Chrome devices of the OS; constraints win.

use lb_api::methods::fingerprint::generate::Constraints;
use lb_catalog::Catalog;
use lb_catalog::records::hardware::HardwareStatsRecord;
use lb_platform::host::HostFacts;
use lb_profile_schema::device::os::OsName;

use crate::error::{GenerateResult, missing};
use crate::random::Draws;

/// Cores and memory in GB.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hardware {
    /// Logical cores.
    pub cores: u16,
    /// Memory in GB.
    pub memory_gb: u16,
}

fn stats(catalog: &Catalog, os: OsName) -> GenerateResult<&HardwareStatsRecord> {
    let key = super::os::key(os);
    catalog
        .hardware
        .iter()
        .find(|h| h.os == os && h.id.0.starts_with(key))
        .ok_or_else(|| missing("hardware statistics", key))
}

/// Draws cores and memory; with the host known, never more cores than it has (WebAssembly workers measure them).
pub fn hardware(
    catalog: &Catalog,
    os: OsName,
    constraints: &Constraints,
    host: Option<&HostFacts>,
    draws: &mut Draws,
) -> GenerateResult<Hardware> {
    let stats = stats(catalog, os)?;
    let cores = match constraints.cores {
        Some(cores) => cores,
        None => {
            let most = host.map_or(u16::MAX, |h| if h.cores == 0 { u16::MAX } else { h.cores });
            let weights: Vec<f64> = stats
                .cores
                .iter()
                .map(|s| if s.value <= most { s.share } else { 0.0 })
                .collect();
            let index = draws
                .weighted(&weights)
                .ok_or_else(|| missing("core counts", super::os::key(os)))?;
            stats.cores[index].value
        }
    };
    let memory_gb = match constraints.memory_gb {
        Some(memory) => memory,
        None => {
            let usable: Vec<f64> = stats
                .device_memory
                .iter()
                .map(|s| if s.value >= 2.0 { s.share } else { 0.0 })
                .collect();
            let index = draws
                .weighted(&usable)
                .ok_or_else(|| missing("memory sizes", super::os::key(os)))?;
            stats.device_memory[index].value as u16
        }
    };
    Ok(Hardware { cores, memory_gb })
}
