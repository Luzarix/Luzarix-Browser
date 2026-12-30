//! The update of a copy that no installer knows: the programs of the new archive take the place of the old ones. Windows
//! replaces no program that runs, but renames one: the old one goes aside (`<name>.<n>.old`) and is deleted at a later
//! start. Either every program is replaced or none.

use std::io::{self, Cursor, Error};
use std::path::{Path, PathBuf};

use lb_platform::paths::PORTABLE_FOLDER;
use zip::ZipArchive;

/// Where the new programs wait, in the folder of the programs.
const WAITING: &str = "update.part";
const ASIDE: &str = "old";

/// A program that has moved: from where, to where.
type Move = (PathBuf, PathBuf);

/// Puts the programs of `archive` into `folder`.
pub fn replace(archive: &[u8], folder: &Path) -> io::Result<()> {
    let waiting = folder.join(WAITING);
    let _ = std::fs::remove_dir_all(&waiting);
    let replaced = unpack(archive, &waiting).and_then(|names| swap(&names, &waiting, folder));
    let _ = std::fs::remove_dir_all(&waiting);
    replaced
}

/// Unpacks the files of the archive's one folder into `target`; the data folder in it is the person's and stays out.
fn unpack(archive: &[u8], target: &Path) -> io::Result<Vec<PathBuf>> {
    let mut zip = ZipArchive::new(Cursor::new(archive)).map_err(Error::other)?;
    let mut names = Vec::new();
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index).map_err(Error::other)?;
        let inside = entry
            .enclosed_name()
            .ok_or_else(|| Error::other("an entry leaves the archive's folder"))?;
        let name: PathBuf = inside.components().skip(1).collect();
        if entry.is_dir() || name.as_os_str().is_empty() || name.starts_with(PORTABLE_FOLDER) {
            continue;
        }
        let path = target.join(&name);
        std::fs::create_dir_all(path.parent().unwrap_or(target))?;
        let mut file = std::fs::File::create(&path)?;
        io::copy(&mut entry, &mut file)?;
        file.sync_all()?;
        names.push(name);
    }
    if names.is_empty() {
        return Err(Error::other("the archive has no programs"));
    }
    Ok(names)
}

/// Moves every file of `waiting` to its place in `folder`; after a failure everything is where it was.
fn swap(names: &[PathBuf], waiting: &Path, folder: &Path) -> io::Result<()> {
    let mut moved: Vec<Move> = Vec::new();
    let done = names.iter().try_for_each(|name| {
        let place = folder.join(name);
        if place.exists() {
            go(&mut moved, &place, &aside(&place))?;
        }
        std::fs::create_dir_all(place.parent().unwrap_or(folder))?;
        go(&mut moved, &waiting.join(name), &place)
    });
    if done.is_err() {
        for (from, to) in moved.iter().rev() {
            let _ = std::fs::rename(to, from);
        }
    }
    done
}

fn go(moved: &mut Vec<Move>, from: &Path, to: &Path) -> io::Result<()> {
    std::fs::rename(from, to)?;
    moved.push((from.to_path_buf(), to.to_path_buf()));
    Ok(())
}

/// The first free name for a file that gives way.
fn aside(place: &Path) -> PathBuf {
    let name = place.file_name().unwrap_or_default().to_string_lossy();
    (0..)
        .map(|n: u32| place.with_file_name(format!("{name}.{n}.{ASIDE}")))
        .find(|path| !path.exists())
        .unwrap_or_else(|| place.with_extension(ASIDE))
}

/// Deletes what earlier updates left in `folder`; a service that still runs keeps its file until the next start. Says
/// whether there was anything: the programs have been replaced then.
pub fn clear_replaced(folder: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return false;
    };
    let mut found = false;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|end| end == ASIDE) {
            found = true;
            let _ = std::fs::remove_file(path);
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    fn archive(files: &[(&str, &str)]) -> Vec<u8> {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, content) in files {
            zip.start_file(*name, zip::write::SimpleFileOptions::default())
                .expect("an entry");
            zip.write_all(content.as_bytes()).expect("its content");
        }
        zip.finish().expect("an archive").into_inner()
    }

    fn read(folder: &Path, name: &str) -> String {
        std::fs::read_to_string(folder.join(name)).expect("a file")
    }

    #[test]
    fn programs_are_replaced_and_the_data_folder_is_not_touched() {
        let folder = tempfile::tempdir().expect("a folder");
        let folder = folder.path();
        std::fs::create_dir(folder.join(PORTABLE_FOLDER)).expect("the data folder");
        let mine = format!("{PORTABLE_FOLDER}/README.txt");
        for (name, content) in [("lbd.exe", "old"), (mine.as_str(), "mine")] {
            std::fs::write(folder.join(name), content).expect("a file");
        }
        let theirs = format!("Luzarix Browser/{mine}");
        let newer = archive(&[
            ("Luzarix Browser/lbd.exe", "new"),
            ("Luzarix Browser/lb-mcp.exe", "added"),
            (theirs.as_str(), "theirs"),
        ]);
        replace(&newer, folder).expect("replaced");
        assert_eq!(read(folder, "lbd.exe"), "new");
        assert_eq!(read(folder, "lb-mcp.exe"), "added");
        assert_eq!(read(folder, &mine), "mine");
        assert_eq!(read(folder, "lbd.exe.0.old"), "old");
        assert!(!folder.join(WAITING).exists());
        assert!(clear_replaced(folder) && !clear_replaced(folder));
        assert!(!folder.join("lbd.exe.0.old").exists() && folder.join("lbd.exe").exists());
    }

    #[test]
    fn a_program_that_cannot_be_replaced_leaves_all_as_they_were() {
        let folder = tempfile::tempdir().expect("a folder");
        let folder = folder.path();
        std::fs::write(folder.join("lbctl.exe"), "old").expect("a file");
        // A file where the archive needs a folder: the second program has no place to go.
        std::fs::write(folder.join("tools"), "in the way").expect("a file");
        let newer = archive(&[("P/lbctl.exe", "new"), ("P/tools/lbd.exe", "new")]);
        assert!(replace(&newer, folder).is_err());
        assert_eq!(read(folder, "lbctl.exe"), "old");
        assert!(!folder.join("lbctl.exe.0.old").exists() && !folder.join(WAITING).exists());
    }

    #[test]
    fn nothing_leaves_the_folder_and_an_empty_archive_replaces_nothing() {
        let folder = tempfile::tempdir().expect("a folder");
        let outside = archive(&[("P/../../evil.exe", "x")]);
        assert!(replace(&outside, folder.path()).is_err());
        assert!(replace(&archive(&[]), folder.path()).is_err());
        assert!(replace(b"not an archive", folder.path()).is_err());
        assert_eq!(std::fs::read_dir(folder.path()).expect("read").count(), 0);
    }
}
