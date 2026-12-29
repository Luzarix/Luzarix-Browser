//! Where the service keeps its data and how its endpoints are named.

use std::io;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

/// Name of the product folder.
pub const PRODUCT_FOLDER: &str = "Luzarix Browser";

/// Environment variable that moves the data folder (tests, a second service for development).
pub const DATA_DIR_VARIABLE: &str = "LB_DATA_DIR";

/// A folder of this name beside the programs makes their copy portable: the data are kept in it, and nothing outside
/// belongs to the copy (ADR 0028).
pub const PORTABLE_FOLDER: &str = "Luzarix Browser Data";

/// Bytes of the hash that tells one portable copy from another.
const COPY_BYTES: usize = 8;

/// The data folder of the program that asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataFolder {
    /// Where it is.
    pub path: PathBuf,
    /// Whether it travels with the programs beside it.
    pub portable: bool,
}

/// The data folder: the one `LB_DATA_DIR` names, else the portable one beside this program, else the user's
/// (`%LOCALAPPDATA%\Luzarix Browser` on Windows, `~/Library/Application Support/Luzarix Browser` on macOS).
pub fn data_folder() -> io::Result<DataFolder> {
    if let Some(explicit) = explicit_data() {
        return Ok(DataFolder {
            path: explicit,
            portable: false,
        });
    }
    let portable = portable_data(&own_folder()?);
    Ok(DataFolder {
        portable: portable.is_some(),
        path: match portable {
            Some(folder) => folder,
            None => os_base()?.join(PRODUCT_FOLDER),
        },
    })
}

/// The path of the [`data_folder`].
pub fn data_dir() -> io::Result<PathBuf> {
    Ok(data_folder()?.path)
}

/// The portable data folder of the programs in the folder `programs`, when their copy has one.
pub fn portable_data(programs: &Path) -> Option<PathBuf> {
    let folder = programs.join(PORTABLE_FOLDER);
    folder.is_dir().then_some(folder)
}

fn explicit_data() -> Option<PathBuf> {
    std::env::var_os(DATA_DIR_VARIABLE).map(PathBuf::from)
}

/// The folder of the running program.
fn own_folder() -> io::Result<PathBuf> {
    let program = std::env::current_exe()?;
    Ok(program.parent().unwrap_or(&program).to_path_buf())
}

/// What tells the portable copy with the data folder `data` from every other: a hash of the folder's real path, so that
/// two copies are two, and one is the same however it was opened.
pub fn portable_copy(data: &Path) -> io::Result<String> {
    let real = std::fs::canonicalize(data)?;
    let hash = Sha256::digest(plain(&real.to_string_lossy()).as_bytes());
    Ok(hash[..COPY_BYTES]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

/// A real path as Windows shows it to people, without the prefix `\\?\`.
fn plain(path: &str) -> String {
    match path.strip_prefix(r"\\?\UNC\") {
        Some(share) => format!(r"\\{share}"),
        None => path.strip_prefix(r"\\?\").unwrap_or(path).to_string(),
    }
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
/// folder on macOS. A portable copy has one of its own.
pub fn api_endpoint() -> io::Result<String> {
    api_endpoint_of(&own_folder()?)
}

/// The endpoint of the service whose `lbd` is in the folder `programs`.
pub fn api_endpoint_of(programs: &Path) -> io::Result<String> {
    if let Ok(explicit) = std::env::var(API_ENDPOINT_VARIABLE) {
        return Ok(explicit);
    }
    match portable_data(programs) {
        Some(data) if explicit_data().is_none() => portable_endpoint(&data),
        _ => endpoint("luzarix-browser"),
    }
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

#[cfg(windows)]
fn portable_endpoint(data: &Path) -> io::Result<String> {
    Ok(format!(
        "{}-{}",
        endpoint("luzarix-browser")?,
        portable_copy(data)?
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

#[cfg(not(windows))]
fn portable_endpoint(data: &Path) -> io::Result<String> {
    Ok(data.join("lbd.sock").to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_real_path_is_the_one_people_see() {
        assert_eq!(plain(r"\\?\E:\Browser"), r"E:\Browser");
        assert_eq!(plain(r"\\?\UNC\server\share\x"), r"\\server\share\x");
        assert_eq!(plain("/Volumes/stick"), "/Volumes/stick");
    }
}
