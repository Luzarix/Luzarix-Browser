//! A profile's databases have one user at a time. The processes of an engine live on for a moment after its main one
//! ended (for seconds on a busy computer, when it was killed) and hold them open. An engine that starts then finds them
//! locked: Chrome goes on without the profile's cookies and makes its local storage anew, empty. So whoever is about to
//! use them waits until they are free.

use std::path::Path;
use std::time::Duration;

use tokio::time::Instant;

/// How long the databases may stay in use before that is a failure.
const PATIENCE: Duration = Duration::from_secs(60);
const AGAIN: Duration = Duration::from_millis(50);

/// One database for each process of an engine that keeps any: the network process, the storage process, the main one.
const DATABASES: [&str; 4] = [
    "Default/Network/Cookies",
    "Default/Local Storage/leveldb/LOCK",
    "Default/Session Storage/LOCK",
    "Default/History",
];

/// Whether a process has the file open. (Elsewhere than on Windows an open file locks nobody out.)
#[cfg(windows)]
fn is_open(file: &Path) -> bool {
    use std::os::windows::fs::OpenOptionsExt;

    const SHARING_VIOLATION: i32 = 32;
    std::fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(file)
        .is_err_and(|error| error.raw_os_error() == Some(SHARING_VIOLATION))
}

#[cfg(not(windows))]
fn is_open(_file: &Path) -> bool {
    false
}

/// Waits until no process has the databases of `user_data` open; the problem when one keeps them.
pub(crate) async fn until_free(user_data: &Path) -> Result<(), String> {
    let until = Instant::now() + PATIENCE;
    while let Some(held) = DATABASES.iter().find(|name| is_open(&user_data.join(name))) {
        if Instant::now() >= until {
            return Err(format!(
                "another program keeps the profile's files open ({held})"
            ));
        }
        tokio::time::sleep(AGAIN).await;
    }
    Ok(())
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    fn cookies(name: &str) -> std::path::PathBuf {
        let folder = std::env::temp_dir().join(format!("lb-in-use-{name}-{}", std::process::id()));
        std::fs::create_dir_all(folder.join("Default/Network")).expect("folder");
        std::fs::write(folder.join(DATABASES[0]), b"cookies").expect("cookies");
        folder
    }

    #[tokio::test]
    async fn a_start_waits_for_the_process_that_still_has_the_cookies() {
        let profile = cookies("waits");
        let held = std::fs::File::open(profile.join(DATABASES[0])).expect("open");
        let begun = Instant::now();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(300)).await;
            drop(held);
        });
        until_free(&profile).await.expect("free in the end");
        assert!(begun.elapsed() >= Duration::from_millis(300));
        until_free(Path::new("no such profile"))
            .await
            .expect("a new profile has no files");
    }

    #[tokio::test(start_paused = true)]
    async fn files_that_are_never_let_go_are_a_failure() {
        let profile = cookies("fails");
        let _held = std::fs::File::open(profile.join(DATABASES[0])).expect("open");
        let problem = until_free(&profile).await.expect_err("held for good");
        assert!(problem.contains("Cookies"), "{problem}");
    }
}
