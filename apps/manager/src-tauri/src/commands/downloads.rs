//! Files the manager writes into the Downloads folder: under names Windows takes, never over a file that is there.

use std::path::{Path, PathBuf};

use tauri::{AppHandle, Manager};

use crate::error::{AppError, AppResult};

/// Where `file_name` goes: into the Downloads folder, with a number when a file of that name is there.
pub fn target(app: &AppHandle, file_name: &str) -> AppResult<PathBuf> {
    let folder = app.path().download_dir().map_err(|e| AppError {
        kind: "not_supported".into(),
        message: format!("no Downloads folder: {e}"),
        detail: None,
    })?;
    Ok(free(&folder.join(file_name), Path::exists))
}

/// `name` without characters Windows refuses (`<>:"/\|?*` and control characters); `otherwise` when nothing is left.
pub fn safe_name(name: &str, otherwise: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_control() || "<>:\"/\\|?*".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    let trimmed = cleaned.trim().trim_end_matches('.');
    if trimmed.is_empty() {
        otherwise.into()
    } else {
        trimmed.into()
    }
}

/// `path`, or `<stem> (2).<extension>` and so on while a file of that name is there.
fn free(path: &Path, taken: impl Fn(&Path) -> bool) -> PathBuf {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let extension = path
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    let mut candidate = path.to_path_buf();
    let mut number = 1;
    while taken(&candidate) {
        number += 1;
        candidate = path.with_file_name(format!("{stem} ({number}){extension}"));
    }
    candidate
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_lose_the_characters_windows_refuses() {
        let name = safe_name("Shop: 1/2 cookies.json", "cookies.txt");
        assert_eq!(name, "Shop_ 1_2 cookies.json");
        assert_eq!(safe_name("  ..  ", "cookies.txt"), "cookies.txt");
    }

    #[test]
    fn a_file_that_is_there_is_not_replaced() {
        let folder = Path::new("downloads");
        let there = [
            folder.join("2 profiles.lbprofile"),
            folder.join("2 profiles (2).lbprofile"),
        ];
        let taken = |path: &Path| there.iter().any(|known| known == path);
        let numbered = free(&there[0], taken);
        assert_eq!(numbered, folder.join("2 profiles (3).lbprofile"));
        let alone = folder.join("Shop.lbprofile");
        assert_eq!(free(&alone, taken), alone);
    }
}
