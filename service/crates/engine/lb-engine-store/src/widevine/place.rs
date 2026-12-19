//! The CDM in a host's own user data folder, `<host>/WidevineCdm/<version>/`, where the engine's Widevine component
//! installer registers it at start: hard links to the service's files (copies where a link fails), built under a
//! `.part` name and renamed when whole; any other version there is removed.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use super::Installed;

/// The folder of the CDM inside a host's user data folder.
pub const HOST_FOLDER: &str = "WidevineCdm";

/// Gives the host folder `host_data` the CDM `installed`, or takes it away (`None`). Returns whether the host has it.
pub fn place(installed: Option<&Installed>, host_data: &Path) -> io::Result<bool> {
    let root = host_data.join(HOST_FOLDER);
    let keep = installed.map(|i| i.version.as_str());
    for entry in std::fs::read_dir(&root).into_iter().flatten().flatten() {
        if Some(entry.file_name().to_string_lossy().as_ref()) != keep {
            remove(&entry.path())?;
        }
    }
    let Some(installed) = installed else {
        return Ok(false);
    };
    let target = root.join(&installed.version);
    let wanted = files(&installed.folder)?;
    if target.is_dir() && files(&target)? == wanted {
        return Ok(true);
    }
    remove(&target)?;
    let part = root.join(format!("{}.part", installed.version));
    remove(&part)?;
    let linked = wanted
        .keys()
        .try_for_each(|file| link(&installed.folder.join(file), &part.join(file)));
    if let Err(error) = linked {
        let _ = std::fs::remove_dir_all(&part);
        return Err(error);
    }
    std::fs::rename(&part, &target)?;
    Ok(true)
}

fn remove(path: &Path) -> io::Result<()> {
    let result = if path.is_dir() {
        std::fs::remove_dir_all(path)
    } else {
        std::fs::remove_file(path)
    };
    match result {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

fn link(source: &Path, target: &Path) -> io::Result<()> {
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::hard_link(source, target).or_else(|_| std::fs::copy(source, target).map(|_| ()))
}

/// Every file under `root` with its size, by relative path.
fn files(root: &Path) -> io::Result<BTreeMap<PathBuf, u64>> {
    let mut found = BTreeMap::new();
    let mut folders = vec![PathBuf::new()];
    while let Some(relative) = folders.pop() {
        for entry in std::fs::read_dir(root.join(&relative))? {
            let entry = entry?;
            let path = relative.join(entry.file_name());
            let kind = entry.file_type()?;
            if kind.is_dir() {
                folders.push(path);
            } else if kind.is_file() {
                found.insert(path, entry.metadata()?.len());
            }
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cdm(root: &Path, version: &str) -> Installed {
        let folder = root.join(version);
        let dll = folder.join("_platform_specific").join("win_x64");
        std::fs::create_dir_all(&dll).expect("folders");
        std::fs::write(folder.join("manifest.json"), version).expect("manifest");
        std::fs::write(dll.join("widevinecdm.dll"), b"dll").expect("library");
        Installed {
            version: version.into(),
            folder,
        }
    }

    #[test]
    fn a_host_gets_the_version_and_loses_others() {
        let work = std::env::temp_dir().join(format!("lb-widevine-place-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&work);
        let host = work.join("host");
        let old = cdm(&work.join("service"), "4.10.3000.0");
        assert!(place(Some(&old), &host).expect("placed"));
        let new = cdm(&work.join("service"), "4.10.3112.0");
        std::fs::write(host.join(HOST_FOLDER).join("stray.part"), b"").expect("a leftover");
        assert!(place(Some(&new), &host).expect("placed again"));
        let placed = host.join(HOST_FOLDER);
        let names: Vec<String> = std::fs::read_dir(&placed)
            .expect("the host folder")
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["4.10.3112.0"]);
        let dll = placed.join("4.10.3112.0/_platform_specific/win_x64/widevinecdm.dll");
        assert_eq!(std::fs::read(dll).ok(), Some(b"dll".to_vec()));
        assert!(place(Some(&new), &host).expect("already there"));
        assert!(!place(None, &host).expect("taken away"));
        assert_eq!(std::fs::read_dir(&placed).map(|d| d.count()).ok(), Some(0));
        let _ = std::fs::remove_dir_all(&work);
    }
}
