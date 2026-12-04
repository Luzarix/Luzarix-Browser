//! What the host can do. Code above the platform layer asks for capabilities, never for the OS.

/// The host operating system family.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostOs {
    /// Windows.
    Windows,
    /// macOS.
    MacOs,
}

/// Capabilities of the computer the service runs on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostCapabilities {
    /// OS family.
    pub os: HostOs,
    /// OS build (`26100` on Windows, the version on macOS); empty when unknown.
    pub os_build: String,
    /// `x86_64` or `aarch64`.
    pub arch: &'static str,
    /// Processes can be grouped so that they end with their owner.
    pub process_groups: bool,
    /// Data can be protected for the current user.
    pub user_data_protection: bool,
    /// The endpoint access list can be limited to the current user.
    pub user_only_endpoints: bool,
}

impl HostCapabilities {
    /// The capabilities of this computer.
    pub fn detect() -> HostCapabilities {
        HostCapabilities {
            os: if cfg!(windows) {
                HostOs::Windows
            } else {
                HostOs::MacOs
            },
            os_build: os_build(),
            arch: std::env::consts::ARCH,
            process_groups: true,
            user_data_protection: cfg!(windows),
            user_only_endpoints: true,
        }
    }
}

#[cfg(windows)]
fn os_build() -> String {
    crate::win::version::current_build().unwrap_or_default()
}

#[cfg(not(windows))]
fn os_build() -> String {
    String::new()
}
