//! One holder at a time, on this computer's disk and on the one `LB_STICK` names (FAT32 or exFAT, `ci/stick.ps1`).

use std::path::PathBuf;

use fslock_guard::LockFileGuard;

/// A folder of the test's own on each disk.
fn folders(name: &str) -> Vec<PathBuf> {
    let stick = std::env::var_os("LB_STICK").map(PathBuf::from);
    let disks = std::iter::once(std::env::temp_dir()).chain(stick);
    disks
        .map(|disk| {
            let folder = disk.join(format!("lb-lock-{name}-{}", std::process::id()));
            std::fs::create_dir_all(&folder).expect("a folder for the test");
            folder
        })
        .collect()
}

#[test]
fn one_holds_it_at_a_time() {
    for folder in folders("one") {
        let file = folder.join("state.lock");
        let first = LockFileGuard::try_lock(&file).expect("the disk can lock");
        assert!(first.is_some(), "{}", folder.display());
        let second = LockFileGuard::try_lock(&file).expect("a held lock is no error");
        assert!(second.is_none(), "{}", folder.display());
        drop(first);
        LockFileGuard::lock(&file).expect("the lock is free again");
        std::fs::remove_dir_all(folder).expect("nothing holds the folder");
    }
}

#[test]
fn the_holder_can_delete_the_file() {
    for folder in folders("delete") {
        let file = folder.join("state.lock");
        let other = folder.join("other.lock");
        std::fs::write(&other, "").expect("another file");
        let held = LockFileGuard::lock(&file).expect("the lock is free");
        assert!(held.delete_lock_file(&other).is_err(), "not its file");
        let held = LockFileGuard::lock(&file).expect("the lock is free again");
        held.delete_lock_file(&file).expect("its own file");
        assert!(!file.exists());
        std::fs::remove_dir_all(folder).expect("nothing holds the folder");
    }
}
