//! Cores and memory from the statistics of real Chrome devices of the OS; constraints win. The statistics know each value
//! alone, over desktops and laptops together, so what is known of the computers themselves goes into the weights: how many
//! of those with a number of processors are desktops, what the weakest computer with the chosen card had, what the OS
//! needs, and that memory grows with the processors. Graphics that are a part of the processor leave little to draw: this
//! computer's come with its number, others with those of the processors that were sold.

use lb_api::methods::fingerprint::generate::{Constraints, DeviceClass};
use lb_catalog::records::cards::SoldIn;
use lb_catalog::records::gpu::GpuSetRecord;
use lb_catalog::records::hardware::{CoreShare, HardwareStatsRecord};
use lb_platform::host::HostFacts;
use lb_profile_schema::device::os::OsName;

use crate::error::{GenerateResult, missing};
use crate::random::Draws;
use crate::steps::gpu::{Choice, UNLISTED_WEIGHT, chip_cores};

/// Windows 11 does not install on less, in GB.
const LEAST_WINDOWS_MEMORY: u16 = 4;
/// From this much memory on, in GB, V8 gives every page the same heap limit; below it a page reads the real memory from
/// it, and the engine can lower that limit but not raise it.
const FULL_HEAP_MEMORY: u16 = 8;
/// GB of memory for one logical processor that computers usually have; others are made too, but few.
const USUAL_SHARE: std::ops::RangeInclusive<f64> = 0.4..=6.0;
/// How common the others are against the usual ones.
const UNUSUAL: f64 = 0.1;

/// Cores and memory in GB.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hardware {
    /// Logical cores.
    pub cores: u16,
    /// Memory in GB.
    pub memory_gb: u16,
}

fn stats<'a>(from: &Choice<'a>) -> GenerateResult<&'a HardwareStatsRecord> {
    let key = super::os::key(from.os);
    from.catalog
        .hardware
        .iter()
        .find(|h| h.os == from.os && h.id.0.starts_with(key))
        .ok_or_else(|| missing("hardware statistics", key))
}

/// The most logical processors the device can have: the wanted number, and never more than the host has (WebAssembly
/// workers measure them).
pub fn most_cores(constraints: &Constraints, host: Option<&HostFacts>) -> u16 {
    let real = host.map_or(0, |h| h.cores);
    let most = if real == 0 { u16::MAX } else { real };
    constraints.cores.map_or(most, |wanted| wanted.min(most))
}

/// The most memory the device can have, in GB. A computer with 4 GB may see 3: its graphics keep a part.
fn most_memory(host: Option<&HostFacts>) -> u16 {
    match host.map_or(0, |h| h.memory_gb) {
        0 | FULL_HEAP_MEMORY.. => u16::MAX,
        real => real.max(LEAST_WINDOWS_MEMORY),
    }
}

/// How common the number of processors is among computers of the class.
fn cores_weight(share: &CoreShare, class: DeviceClass) -> f64 {
    let desktops = share.desktops.unwrap_or(0.5);
    share.share
        * match class {
            DeviceClass::Desktop => desktops,
            DeviceClass::Laptop => 1.0 - desktops,
        }
}

fn draw_cores(
    from: &Choice<'_>,
    class: DeviceClass,
    least: u16,
    draws: &mut Draws,
) -> GenerateResult<u16> {
    let shares = &stats(from)?.cores;
    let weights = |least: u16| -> Vec<f64> {
        let possible = least..=from.most_cores;
        let weight = |s: &CoreShare| match possible.contains(&s.value) {
            true => cores_weight(s, class),
            false => 0.0,
        };
        shares.iter().map(weight).collect()
    };
    let mut known = weights(least);
    if known.iter().all(|weight| *weight <= 0.0) {
        // This computer has fewer than any that was sold with the card: what it has comes first.
        known = weights(0);
    }
    let index = draws
        .weighted(&known)
        .ok_or_else(|| missing("core counts", super::os::key(from.os)))?;
    Ok(shares[index].value)
}

/// Draws one of the numbers that the processors with the chosen graphics have.
fn draw_chip(
    from: &Choice<'_>,
    class: DeviceClass,
    chips: &[u16],
    draws: &mut Draws,
) -> GenerateResult<u16> {
    let shares = &stats(from)?.cores;
    let weight = |cores: &u16| {
        let listed = shares.iter().find(|s| s.value == *cores);
        let weight = listed.map_or(0.0, |s| cores_weight(s, class));
        weight.max(UNLISTED_WEIGHT)
    };
    let weights: Vec<f64> = chips.iter().map(weight).collect();
    let index = draws
        .weighted(&weights)
        .ok_or_else(|| missing("core counts", super::os::key(from.os)))?;
    Ok(chips[index])
}

fn draw_memory(
    from: &Choice<'_>,
    cores: u16,
    least: u16,
    draws: &mut Draws,
) -> GenerateResult<u16> {
    let shares = &stats(from)?.device_memory;
    let most = most_memory(from.host);
    let least = least.max(match from.os {
        OsName::Windows => LEAST_WINDOWS_MEMORY,
        OsName::Macos => 0,
    });
    // A computer with less than any that was sold with the card has: what the OS needs is the least then.
    let least = if least > most {
        LEAST_WINDOWS_MEMORY
    } else {
        least
    };
    let possible = f64::from(least)..=f64::from(most);
    let weights: Vec<f64> = shares
        .iter()
        .map(|s| {
            let usual = USUAL_SHARE.contains(&(s.value / f64::from(cores)));
            match possible.contains(&s.value) {
                true => s.share * if usual { 1.0 } else { UNUSUAL },
                false => 0.0,
            }
        })
        .collect();
    let index = draws
        .weighted(&weights)
        .ok_or_else(|| missing("memory sizes", super::os::key(from.os)))?;
    Ok(shares[index].value as u16)
}

/// Draws cores and memory for a computer of the class with the card `gpu`; `sold` tells what the weakest one had.
pub fn hardware(
    from: &Choice<'_>,
    class: DeviceClass,
    constraints: &Constraints,
    (gpu, sold): (&GpuSetRecord, Option<&SoldIn>),
    draws: &mut Draws,
) -> GenerateResult<Hardware> {
    let cores = match (constraints.cores, chip_cores(from, gpu).as_slice()) {
        (Some(cores), _) | (None, &[cores]) => cores,
        (None, []) => draw_cores(from, class, sold.map_or(0, |s| s.least_cores), draws)?,
        (None, chips) => draw_chip(from, class, chips, draws)?,
    };
    let memory_gb = match constraints.memory_gb {
        Some(memory) => memory,
        None => draw_memory(from, cores, sold.map_or(0, |s| s.least_memory_gb), draws)?,
    };
    Ok(Hardware { cores, memory_gb })
}
