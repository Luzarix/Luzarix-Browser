use std::path::PathBuf;

use super::ArtiNetwork;

/// The client takes its folder on this computer's disk and on the one `LB_STICK` names (`ci/stick.ps1`): a portable
/// copy keeps it on a USB stick, which has no NTFS. Nothing is asked of the network.
#[tokio::test]
async fn the_folder_may_be_on_a_stick() {
    let stick = std::env::var_os("LB_STICK").map(PathBuf::from);
    for disk in std::iter::once(std::env::temp_dir()).chain(stick) {
        let folder = disk.join(format!("lb-tor-folder-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a folder for the test");
        let made = ArtiNetwork::at(folder.clone()).made().await;
        assert!(made.is_ok(), "{}: {:?}", disk.display(), made.err());
        drop(made);
        // The client lets go of its files a moment after its end: a folder that stays is only left in a temporary place.
        let _ = std::fs::remove_dir_all(folder);
    }
}
