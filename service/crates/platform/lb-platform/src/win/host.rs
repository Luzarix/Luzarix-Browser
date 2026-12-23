//! Host facts on Windows: the registry for the OS, adapters, voices, languages, layouts and fonts; Win32 for memory
//! and the monitors (enumerated per-monitor DPI aware, so sizes are physical and the scaling is real).

use std::ptr;

use windows_sys::Win32::Foundation::{LPARAM, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO,
};
use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForMonitor, MDT_EFFECTIVE_DPI,
    SetThreadDpiAwarenessContext,
};

use super::registry;
use crate::host::{HostFacts, HostGpu, HostScreen};

const ADAPTERS: &str =
    r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
const VOICES: &str = r"SOFTWARE\Microsoft\Speech_OneCore\Voices\Tokens";
const FONTS: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Fonts";

pub(crate) fn facts() -> HostFacts {
    let build = super::version::current_build();
    let version = build
        .as_deref()
        .and_then(|b| b.parse::<u32>().ok())
        .map(|b| if b >= 22000 { "11" } else { "10" }.to_string());
    HostFacts {
        os: "windows",
        arch: "",
        os_version: version,
        os_build: build,
        cores: 0,
        memory_gb: memory_gb(),
        gpus: gpus(),
        screens: screens(),
        languages: registry::strings(
            HKEY_CURRENT_USER,
            r"Control Panel\International\User Profile",
            "Languages",
        ),
        keyboard_layouts: keyboard_layouts(),
        voices: voices(),
        font_families: font_families(),
    }
}

fn memory_gb() -> u16 {
    // SAFETY: an all-zero MEMORYSTATUSEX with its length set is a valid argument.
    let mut status: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    status.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
    // SAFETY: `status` is writable and its length is set.
    if unsafe { GlobalMemoryStatusEx(&mut status) } == 0 {
        return 0;
    }
    ((status.ullTotalPhys as f64) / (1u64 << 30) as f64).round() as u16
}

fn gpus() -> Vec<HostGpu> {
    let mut found: Vec<HostGpu> = registry::subkeys(HKEY_LOCAL_MACHINE, ADAPTERS)
        .into_iter()
        .filter(|k| k.len() == 4 && k.bytes().all(|b| b.is_ascii_digit()))
        .filter_map(|k| {
            let key = format!(r"{ADAPTERS}\{k}");
            let bytes =
                registry::quad(HKEY_LOCAL_MACHINE, &key, "HardwareInformation.qwMemorySize");
            Some(HostGpu {
                name: registry::string(HKEY_LOCAL_MACHINE, &key, "DriverDesc")?,
                memory_mb: bytes.and_then(|b| u32::try_from(b >> 20).ok()),
            })
        })
        .collect();
    found.sort_by_key(|gpu| gpu.name.starts_with("Microsoft"));
    found.dedup();
    found
}

fn voices() -> Vec<String> {
    registry::subkeys(HKEY_LOCAL_MACHINE, VOICES)
        .into_iter()
        .filter_map(|token| registry::string(HKEY_LOCAL_MACHINE, &format!(r"{VOICES}\{token}"), ""))
        .collect()
}

fn keyboard_layouts() -> Vec<String> {
    let preload = r"Keyboard Layout\Preload";
    let mut slots = registry::value_names(HKEY_CURRENT_USER, preload);
    slots.sort_by_key(|s| s.parse::<u32>().unwrap_or(u32::MAX));
    slots
        .into_iter()
        .filter_map(|slot| registry::string(HKEY_CURRENT_USER, preload, &slot))
        .map(|id| layout_language(&id))
        .collect()
}

/// A Windows keyboard layout id (`00000409`) as a language tag where known.
pub(crate) fn layout_language(id: &str) -> String {
    match id.to_ascii_lowercase().trim_start_matches("0000") {
        "0409" => "en-US".into(),
        "0809" => "en-GB".into(),
        "0419" => "ru-RU".into(),
        "0422" => "uk-UA".into(),
        "0407" => "de-DE".into(),
        "040c" => "fr-FR".into(),
        "0410" => "it-IT".into(),
        "0c0a" => "es-ES".into(),
        "0415" => "pl-PL".into(),
        _ => id.to_string(),
    }
}

fn font_families() -> Vec<String> {
    let mut families: Vec<String> = registry::value_names(HKEY_LOCAL_MACHINE, FONTS)
        .into_iter()
        .flat_map(|name| name.split(" & ").map(str::to_string).collect::<Vec<_>>())
        .map(|name| family_of(&name))
        .filter(|name| !name.is_empty())
        .collect();
    families.sort();
    families.dedup();
    families
}

/// `Arial Bold Italic (TrueType)` → `Arial`.
pub(crate) fn family_of(entry: &str) -> String {
    let name = entry.split(" (").next().unwrap_or(entry);
    let styles = [
        "Bold",
        "Italic",
        "Oblique",
        "Light",
        "Semilight",
        "Semibold",
        "Black",
        "Regular",
        "Thin",
        "Medium",
        "Condensed",
    ];
    let words: Vec<&str> = name.split_whitespace().collect();
    let end = words
        .iter()
        .rposition(|w| !styles.contains(w))
        .map_or(0, |i| i + 1);
    words[..end].join(" ")
}

unsafe extern "system" fn collect_monitor(
    monitor: HMONITOR,
    _dc: HDC,
    _rect: *mut RECT,
    data: LPARAM,
) -> i32 {
    // SAFETY: `data` is the `Vec<HostScreen>` passed by `screens`, alive during the enumeration.
    let found = unsafe { &mut *(data as *mut Vec<HostScreen>) };
    // SAFETY: an all-zero MONITORINFO with its size set is a valid argument.
    let mut info: MONITORINFO = unsafe { std::mem::zeroed() };
    info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
    let (mut dpi_x, mut dpi_y) = (96u32, 96u32);
    // SAFETY: `monitor` comes from the enumeration; the outputs are writable.
    if unsafe { GetMonitorInfoW(monitor, &mut info) } == 0 {
        return 1;
    }
    // SAFETY: as above.
    unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) };
    let dpr = f64::from(dpi_x.max(96)) / 96.0;
    let css = |v: i32| (f64::from(v) / dpr).round() as i32;
    let (m, w) = (info.rcMonitor, info.rcWork);
    found.push(HostScreen {
        width: css(m.right - m.left) as u32,
        height: css(m.bottom - m.top) as u32,
        left: css(m.left),
        top: css(m.top),
        avail_width: css(w.right - w.left) as u32,
        avail_height: css(w.bottom - w.top) as u32,
        avail_left: css(w.left),
        avail_top: css(w.top),
        dpr,
        primary: info.dwFlags & 1 == 1,
    });
    1
}

fn screens() -> Vec<HostScreen> {
    let mut found: Vec<HostScreen> = Vec::new();
    // SAFETY: changes the DPI awareness of this thread only, restored below.
    let previous =
        unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    // SAFETY: the callback receives a pointer to `found`, which outlives the call.
    unsafe {
        EnumDisplayMonitors(
            ptr::null_mut(),
            ptr::null(),
            Some(collect_monitor),
            &mut found as *mut _ as LPARAM,
        )
    };
    // SAFETY: restores the context returned above.
    unsafe { SetThreadDpiAwarenessContext(previous) };
    found.sort_by_key(|s| !s.primary);
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn font_entries_become_families() {
        assert_eq!(family_of("Arial Bold Italic (TrueType)"), "Arial");
        assert_eq!(family_of("Segoe UI Semilight (TrueType)"), "Segoe UI");
        assert_eq!(family_of("Cambria Math (TrueType)"), "Cambria Math");
        assert_eq!(layout_language("00000419"), "ru-RU");
    }
}
