//! A profile gets a screen that the monitor of its computer can show (ADR 0022).

use std::collections::BTreeSet;

use lb_api::common::geometry::Size;
use lb_api::methods::fingerprint::generate::FingerprintRequest;
use lb_catalog::builtin;
use lb_generator::generate;
use lb_platform::host::{HostFacts, HostGpu, HostScreen};
use lb_profile_schema::Seed;
use lb_profile_schema::device::screens::Screen;

/// A computer whose primary monitor has `width` × `height` CSS pixels at `dpr`, and a small one beside it.
fn host(width: u32, height: u32, dpr: f64) -> HostFacts {
    let monitor = |width, height, dpr, primary| HostScreen {
        width,
        height,
        avail_width: width,
        avail_height: height - 48,
        dpr,
        primary,
        left: 0,
        top: 0,
        avail_left: 0,
        avail_top: 0,
    };
    HostFacts {
        os: "windows",
        arch: "x86_64",
        cores: 16,
        gpus: vec![HostGpu::new("NVIDIA GeForce RTX 3060", Some(12_288))],
        screens: vec![
            monitor(1024, 768, 1.0, false),
            monitor(width, height, dpr, true),
        ],
        ..Default::default()
    }
}

fn screens(host: &HostFacts, request: &FingerprintRequest) -> Vec<Screen> {
    let catalog = builtin::catalog().expect("catalogue");
    (0..200u8)
        .map(|n| {
            let model = generate(
                request,
                &Seed::from_bytes([n; 32]),
                catalog,
                false,
                Some(host),
            );
            model.expect("model").device.screens[0].clone()
        })
        .collect()
}

fn sizes(screens: &[Screen]) -> BTreeSet<(u32, u32)> {
    screens.iter().map(|s| (s.width, s.height)).collect()
}

#[test]
fn a_common_monitor_is_shown_at_every_usual_scale() {
    let seen = sizes(&screens(
        &host(1920, 1080, 1.0),
        &FingerprintRequest::default(),
    ));
    let same_monitor = BTreeSet::from([(1280, 720), (1536, 864), (1920, 1080)]);
    assert_eq!(seen, same_monitor);
}

#[test]
fn a_rare_monitor_shows_the_screens_it_has_room_for() {
    let seen = sizes(&screens(
        &host(3440, 1440, 1.0),
        &FingerprintRequest::default(),
    ));
    assert!(seen.len() > 5, "{seen:?}");
    assert!(
        seen.iter()
            .all(|(width, height)| *width <= 3440 && *height <= 1440)
    );
}

#[test]
fn text_stays_as_large_as_the_user_reads_it() {
    for screen in screens(&host(2560, 1440, 1.5), &FingerprintRequest::default()) {
        assert!(screen.dpr >= 1.2, "{screen:?}");
    }
}

#[test]
fn a_server_without_a_real_monitor_still_has_every_screen() {
    let seen = sizes(&screens(
        &host(1024, 768, 1.0),
        &FingerprintRequest::default(),
    ));
    assert!(seen.contains(&(1920, 1080)) && seen.len() > 5, "{seen:?}");
}

#[test]
fn a_wanted_size_is_taken_as_it_is() {
    let mut request = FingerprintRequest::default();
    request.constraints.screen = Some(Size {
        width: 2560,
        height: 1440,
    });
    let seen = sizes(&screens(&host(1920, 1080, 1.0), &request));
    assert_eq!(seen, BTreeSet::from([(2560, 1440)]));
}
