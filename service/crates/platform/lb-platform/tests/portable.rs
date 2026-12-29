//! Behaviour of the platform layer that is the same on every OS.

use lb_platform::capabilities::HostCapabilities;
use lb_platform::paths;

#[test]
fn the_data_folder_follows_the_override() {
    // SAFETY of the test: environment changes happen before any thread reads it.
    let folder = std::env::temp_dir().join("lb-platform-data");
    unsafe { std::env::set_var(paths::DATA_DIR_VARIABLE, &folder) };
    assert_eq!(paths::data_dir().expect("data dir"), folder);
    unsafe { std::env::remove_var(paths::DATA_DIR_VARIABLE) };
    assert!(
        paths::data_dir()
            .expect("default")
            .ends_with(paths::PRODUCT_FOLDER)
    );
}

/// A folder of programs, portable or not.
fn programs(name: &str, portable: bool) -> std::path::PathBuf {
    let folder = std::env::temp_dir().join(format!("lb-copy-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let inside = if portable { paths::PORTABLE_FOLDER } else { "" };
    std::fs::create_dir_all(folder.join(inside)).expect("a folder");
    folder
}

#[test]
fn every_portable_copy_has_a_service_of_its_own() {
    let (first, second) = (programs("one", true), programs("two", true));
    let unpacked = programs("unpacked", false);
    let endpoint = |folder: &std::path::Path| paths::api_endpoint_of(folder).expect("endpoint");
    assert_ne!(endpoint(&first), endpoint(&second));
    assert_ne!(endpoint(&first), endpoint(&unpacked));
    assert_eq!(
        endpoint(&unpacked),
        paths::api_endpoint().expect("the user's")
    );
    assert_eq!(paths::portable_data(&unpacked), None);
    if cfg!(windows) {
        let shouted = first.to_string_lossy().to_uppercase();
        assert_eq!(endpoint(std::path::Path::new(&shouted)), endpoint(&first));
    }
    for folder in [first, second, unpacked] {
        std::fs::remove_dir_all(folder).expect("removed");
    }
}

#[test]
fn endpoints_are_per_user_and_per_host() {
    let api = paths::api_endpoint().expect("api endpoint");
    let host = paths::host_endpoint("1234").expect("host endpoint");
    assert_ne!(api, host);
    assert!(host.contains("luzarix-browser-host-1234"));
}

#[test]
fn capabilities_are_detected() {
    let host = HostCapabilities::detect();
    assert!(host.process_groups && host.user_only_endpoints);
    if cfg!(windows) {
        assert!(host.os_build.parse::<u32>().expect("a build number") >= 10240);
    }
}
