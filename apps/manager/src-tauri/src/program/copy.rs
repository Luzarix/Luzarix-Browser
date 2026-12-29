//! This copy of the program: put here by the installer or unpacked from an archive, and in the second case portable
//! (`lb_platform::paths`) or not (ADR 0028).

use std::path::{Path, PathBuf};

use lb_platform::paths;

/// What the installer leaves beside the programs it installed.
const UNINSTALLER: &str = "uninstall.exe";
/// Where the web view of a portable copy keeps its files, in the data folder.
const WEB_FOLDER: &str = "manager-web";

/// The folder of the running program.
pub fn folder() -> Option<PathBuf> {
    let program = std::env::current_exe().ok()?;
    program.parent().map(Path::to_path_buf)
}

/// Whether the service of this copy is beside it, or named by the developer. Without it the manager would show the
/// profiles of another copy, the installed one.
pub fn is_whole() -> bool {
    let service = format!("lbd{}", std::env::consts::EXE_SUFFIX);
    std::env::var_os(lb_api_client::LBD_VARIABLE).is_some()
        || folder().is_some_and(|folder| folder.join(service).is_file())
}

/// The folder of the programs when no installer put them there: an update replaces them file by file.
pub fn unpacked() -> Option<PathBuf> {
    folder().filter(|folder| !folder.join(UNINSTALLER).is_file())
}

/// The data folder of a portable copy.
fn portable() -> Option<PathBuf> {
    let data = paths::data_folder().ok()?;
    data.portable.then_some(data.path)
}

/// Whether the profiles are kept beside the program.
pub fn is_portable() -> bool {
    portable().is_some()
}

/// The folder for the files of the web view; `None` leaves them where Windows' programs of the user have them.
pub fn web_folder() -> Option<PathBuf> {
    portable().map(|data| data.join(WEB_FOLDER))
}

/// The program's name among the running ones: a portable copy is another program than the installed one, so both can be
/// open.
pub fn identifier(product: &str) -> String {
    match portable().and_then(|data| paths::portable_copy(&data).ok()) {
        Some(copy) => format!("{product}.{copy}"),
        None => product.to_string(),
    }
}
