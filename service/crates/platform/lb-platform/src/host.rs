//! Facts about this computer for "like this computer" models (plan §5.3, §5.5): OS version, cores, memory, GPUs,
//! screens with their scaling, voices, languages, keyboard layouts and installed font families. Windows reads them
//! from the OS; macOS reports what it can until stage E (Verified on macOS: no).

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// How old the facts of [`recent_facts`] are at most.
const RECENT: Duration = Duration::from_secs(5);

/// One screen, in CSS pixels (physical pixels divided by the scaling).
#[derive(Debug, Clone, PartialEq)]
pub struct HostScreen {
    /// Width.
    pub width: u32,
    /// Height.
    pub height: u32,
    /// Left edge on the virtual desktop.
    pub left: i32,
    /// Top edge on the virtual desktop.
    pub top: i32,
    /// Width without the taskbar.
    pub avail_width: u32,
    /// Height without the taskbar.
    pub avail_height: u32,
    /// Left edge of the available area.
    pub avail_left: i32,
    /// Top edge of the available area.
    pub avail_top: i32,
    /// Scaling (device pixel ratio).
    pub dpr: f64,
    /// The primary screen.
    pub primary: bool,
}

/// A display adapter.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HostGpu {
    /// Its name (`NVIDIA GeForce GTX 1660`).
    pub name: String,
    /// Dedicated video memory, MiB; absent when the driver does not say.
    pub memory_mb: Option<u32>,
}

impl HostGpu {
    /// An adapter `name` with `memory_mb` of its own.
    pub fn new(name: &str, memory_mb: Option<u32>) -> HostGpu {
        HostGpu {
            name: name.into(),
            memory_mb,
        }
    }
}

/// What the OS says about this computer.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HostFacts {
    /// `windows` or `macos`.
    pub os: &'static str,
    /// Processor architecture: `x86_64` or `arm64`.
    pub arch: &'static str,
    /// Marketing version (`11`).
    pub os_version: Option<String>,
    /// Build (`26200`).
    pub os_build: Option<String>,
    /// A laptop or a tablet, as its firmware says.
    pub portable: bool,
    /// Logical cores.
    pub cores: u16,
    /// Memory, GB (rounded).
    pub memory_gb: u16,
    /// Display adapters, real ones first.
    pub gpus: Vec<HostGpu>,
    /// Screens, the primary one first.
    pub screens: Vec<HostScreen>,
    /// Preferred languages (BCP 47).
    pub languages: Vec<String>,
    /// Keyboard layouts (BCP 47 where known, else the layout id).
    pub keyboard_layouts: Vec<String>,
    /// Installed speech voices.
    pub voices: Vec<String>,
    /// Installed font families.
    pub font_families: Vec<String>,
}

impl HostFacts {
    /// The display adapters as (name, dedicated memory in MiB).
    pub fn adapters(&self) -> Vec<(&str, Option<u32>)> {
        self.gpus
            .iter()
            .map(|gpu| (gpu.name.as_str(), gpu.memory_mb))
            .collect()
    }
}

fn cores() -> u16 {
    std::thread::available_parallelism().map_or(1, |n| u16::try_from(n.get()).unwrap_or(u16::MAX))
}

/// The facts of this computer.
pub fn facts() -> HostFacts {
    let mut facts = sys::facts();
    facts.cores = cores();
    facts.arch = if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        "x86_64"
    };
    facts
}

/// The facts of this computer as they were some seconds ago at most: reading them takes milliseconds, and a hundred
/// models are made at a time.
pub fn recent_facts() -> Arc<HostFacts> {
    static KEPT: Mutex<Option<(Instant, Arc<HostFacts>)>> = Mutex::new(None);
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((read, facts)) = kept.as_ref()
        && read.elapsed() < RECENT
    {
        return Arc::clone(facts);
    }
    let facts = Arc::new(facts());
    *kept = Some((Instant::now(), Arc::clone(&facts)));
    facts
}

/// The OS build (`26200`) alone, without asking for the rest of the facts.
pub fn os_build() -> Option<String> {
    sys::os_build()
}

/// The names other computers may know this one by: its DNS name, alone, with its domain and as `.local`.
pub fn names() -> Vec<String> {
    let mut names = sys::names();
    let short = names.first().and_then(|name| name.split('.').next());
    if let Some(short) = short.map(str::to_string) {
        names.push(format!("{short}.local"));
        names.push(short);
    }
    names.retain(|name| !name.is_empty());
    names.sort();
    names.dedup();
    names
}

#[cfg(windows)]
mod sys {
    pub(super) fn facts() -> super::HostFacts {
        crate::win::host::facts()
    }

    pub(super) fn names() -> Vec<String> {
        crate::win::names::dns_names()
    }

    pub(super) fn os_build() -> Option<String> {
        crate::win::version::current_build()
    }
}

#[cfg(not(windows))]
mod sys {
    pub(super) fn names() -> Vec<String> {
        let mut buffer = [0u8; 256];
        // SAFETY: `buffer` is writable for the length given.
        let status = unsafe { libc::gethostname(buffer.as_mut_ptr().cast(), buffer.len()) };
        let end = buffer.iter().position(|&byte| byte == 0);
        match (status, end) {
            (0, Some(end)) => vec![String::from_utf8_lossy(&buffer[..end]).into_owned()],
            _ => Vec::new(),
        }
    }

    pub(super) fn facts() -> super::HostFacts {
        super::HostFacts {
            os: "macos",
            ..Default::default()
        }
    }

    pub(super) fn os_build() -> Option<String> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recent_facts_are_those_of_this_computer_and_read_once() {
        let first = recent_facts();
        assert_eq!(*first, facts());
        assert!(Arc::ptr_eq(&first, &recent_facts()));
    }
}
