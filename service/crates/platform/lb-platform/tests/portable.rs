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
