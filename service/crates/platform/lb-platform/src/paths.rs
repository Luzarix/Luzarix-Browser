//! Where the service keeps its data and how its endpoints are named.

use std::io;
use std::path::PathBuf;

/// Name of the product folder.
pub const PRODUCT_FOLDER: &str = "Luzarix Browser";

/// Environment variable that moves the data folder (tests, portable setups).
pub const DATA_DIR_VARIABLE: &str = "LB_DATA_DIR";

/// The data folder: `%LOCALAPPDATA%\Luzarix Browser` on Windows, `~/Library/Application Support/Luzarix Browser`
/// on macOS; `LB_DATA_DIR` overrides it.
pub fn data_dir() -> io::Result<PathBuf> {
    if let Some(explicit) = std::env::var_os(DATA_DIR_VARIABLE) {
        return Ok(PathBuf::from(explicit));
    }
    Ok(os_base()?.join(PRODUCT_FOLDER))
}

#[cfg(windows)]
fn os_base() -> io::Result<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "LOCALAPPDATA is not set"))
}

#[cfg(not(windows))]
fn os_base() -> io::Result<PathBuf> {
    let home = std::env::var_os("HOME")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "HOME is not set"))?;
    Ok(PathBuf::from(home)
        .join("Library")
        .join("Application Support"))
}

/// The endpoint of the service API `lba/1` for the current user: a named pipe on Windows, a socket in the data
/// folder on macOS.
pub fn api_endpoint() -> io::Result<String> {
    if let Ok(explicit) = std::env::var(API_ENDPOINT_VARIABLE) {
        return Ok(explicit);
    }
    endpoint("luzarix-browser")
}

/// Environment variable that names another API endpoint (tests, a second service for development).
pub const API_ENDPOINT_VARIABLE: &str = "LB_API_ENDPOINT";

/// The control endpoint of one engine host (`lbc/1`).
pub fn host_endpoint(host_id: &str) -> io::Result<String> {
    endpoint(&format!("luzarix-browser-host-{host_id}"))
}

#[cfg(windows)]
fn endpoint(base: &str) -> io::Result<String> {
    Ok(format!(
        r"\\.\pipe\{base}-{}",
        crate::pipe::current_user_sid()?
    ))
}

#[cfg(not(windows))]
fn endpoint(base: &str) -> io::Result<String> {
    let name = if base == "luzarix-browser" {
        "lbd.sock".to_string()
    } else {
        format!("{base}.sock")
    };
    Ok(data_dir()?.join(name).to_string_lossy().into_owned())
}
