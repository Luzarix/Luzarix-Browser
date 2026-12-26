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

/// The most logical processors the device can have: the wanted number, and never more than the host has (WebAssembly
/// workers measure them).
pub fn most_cores(constraints: &Constraints, host: Option<&HostFacts>) -> u16 {
    let real = host.map_or(0, |h| h.cores);
    let most = if real == 0 { u16::MAX } else { real };
    constraints.cores.map_or(most, |wanted| wanted.min(most))
}

/// Draws cores and memory; the cores between the `least` a computer with the chosen card has and the most the host allows.
pub fn hardware(
    catalog: &Catalog,
    os: OsName,
    constraints: &Constraints,
    host: Option<&HostFacts>,
    least: u16,
    draws: &mut Draws,
) -> GenerateResult<Hardware> {
    let stats = stats(catalog, os)?;
    let cores = match constraints.cores {
        Some(cores) => cores,
        None => {
            let possible = least..=most_cores(constraints, host);
            let weights: Vec<f64> = stats
                .cores
                .iter()
                .map(|s| {
                    if possible.contains(&s.value) {
                        s.share
                    } else {
                        0.0
                    }
                })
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
