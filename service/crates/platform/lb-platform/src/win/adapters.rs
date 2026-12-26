//! The display adapters. DXGI lists those the computer has now, the one that draws the desktop first, with the memory
//! a browser sees; the registry remembers every card that ever had a driver, and stands in where DXGI lists none.

use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, IDXGIFactory1,
};
use windows_sys::Win32::System::Registry::HKEY_LOCAL_MACHINE;

use super::registry;
use crate::host::HostGpu;

const CLASS: &str =
    r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";

/// The adapters, real ones first.
pub(super) fn all() -> Vec<HostGpu> {
    let mut found = present();
    if found.is_empty() {
        found = remembered();
    }
    found.sort_by_key(|gpu| gpu.name.starts_with("Microsoft"));
    let mut seen = Vec::new();
    found.retain(|gpu| {
        let first = !seen.contains(&gpu.name);
        seen.push(gpu.name.clone());
        first
    });
    found
}

fn present() -> Vec<HostGpu> {
    // SAFETY: a plain COM call that gives an interface of its own.
    let Ok(factory) = (unsafe { CreateDXGIFactory1::<IDXGIFactory1>() }) else {
        return Vec::new();
    };
    // SAFETY: the factory lives as long as the iterator; an index past the last adapter is an error, not a fault.
    let adapters = (0..).map_while(|index| unsafe { factory.EnumAdapters1(index) }.ok());
    adapters
        .filter_map(|adapter| {
            // SAFETY: the adapter is alive and describes itself by value.
            let about = unsafe { adapter.GetDesc1() }.ok()?;
            let software = about.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0;
            let text = about.Description.split(|unit| *unit == 0).next()?;
            let name = String::from_utf16_lossy(text).trim().to_string();
            (!software && !name.is_empty()).then(|| HostGpu {
                name,
                memory_mb: u32::try_from(about.DedicatedVideoMemory >> 20).ok(),
            })
        })
        .collect()
}

fn remembered() -> Vec<HostGpu> {
    registry::subkeys(HKEY_LOCAL_MACHINE, CLASS)
        .into_iter()
        .filter(|k| k.len() == 4 && k.bytes().all(|b| b.is_ascii_digit()))
        .filter_map(|k| {
            let key = format!(r"{CLASS}\{k}");
            let memory = "HardwareInformation.qwMemorySize";
            let bytes = registry::quad(HKEY_LOCAL_MACHINE, &key, memory);
            Some(HostGpu {
                name: registry::string(HKEY_LOCAL_MACHINE, &key, "DriverDesc")?,
                memory_mb: bytes.and_then(|b| u32::try_from(b >> 20).ok()),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_adapters_of_this_computer_have_names_once() {
        let found = all();
        let names: std::collections::BTreeSet<&str> =
            found.iter().map(|gpu| gpu.name.as_str()).collect();
        assert_eq!(names.len(), found.len(), "{found:?}");
        assert!(!names.contains(""), "{found:?}");
    }
}
