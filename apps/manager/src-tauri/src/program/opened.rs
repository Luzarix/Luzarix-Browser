//! Transfer files the system opens with the manager (the installer associates `.lbprofile`): given to the first copy of
//! the program, which shows the import dialog.

use std::path::Path;
use std::sync::Mutex;

use tauri::{AppHandle, Emitter, Manager, State};

/// Tells the window that files wait for it.
const EVENT: &str = "files-opened";
const EXTENSION: &str = "lbprofile";

/// The files the window has not taken yet.
#[derive(Debug, Default)]
pub struct OpenedFiles(Mutex<Vec<String>>);

/// The transfer files among a command line's arguments; `folder` is where it was given.
fn transfer_files(arguments: &[String], folder: &Path) -> Vec<String> {
    let files = arguments
        .iter()
        .skip(1)
        .map(|argument| folder.join(argument));
    files
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case(EXTENSION))
        })
        .map(|path| path.to_string_lossy().into_owned())
        .collect()
}

/// Takes over the command line of this copy, or of another one started meanwhile, and shows the window.
pub fn take_over(app: &AppHandle, arguments: &[String], folder: &Path) {
    let files = transfer_files(arguments, folder);
    if !files.is_empty() {
        if let Ok(mut waiting) = app.state::<OpenedFiles>().0.lock() {
            waiting.extend(files);
        }
        let _ = app.emit(EVENT, ());
    }
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

/// The files that wait; they are the window's now.
#[tauri::command]
pub fn opened_files(opened: State<'_, OpenedFiles>) -> Vec<String> {
    let waiting = opened.0.lock();
    waiting
        .map(|mut files| std::mem::take(&mut *files))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_transfer_files_are_taken_from_a_command_line() {
        let folder = std::env::temp_dir();
        let given = ["manager.exe", "--flag", "Shop 1.LBPROFILE", "notes.txt"].map(String::from);
        let expected = folder.join("Shop 1.LBPROFILE");
        assert_eq!(
            transfer_files(&given, &folder),
            [expected.to_string_lossy().into_owned()]
        );
        assert!(transfer_files(&given[..1], &folder).is_empty());
    }
}
