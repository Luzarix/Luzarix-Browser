//! A profile gets a screen that the monitor of its computer can show (ADR 0022).

use std::collections::BTreeSet;

use lb_api::common::geometry::Size;
use lb_api::methods::fingerprint::generate::FingerprintRequest;
use lb_catalog::builtin;
use lb_generator::steps::monitor::Showing;
use lb_generator::{GenerateError, distinct, generate};
use lb_platform::host::{HostFacts, HostGpu, HostScreen};
use lb_profile_schema::Seed;
use lb_profile_schema::device::look::Twins;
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
    assert!(same_monitor.is_subset(&seen) && seen.len() > 5, "{seen:?}");
}

#[test]
fn windows_fill_the_monitor_as_long_as_there_are_such_computers() {
    let (host, catalog) = (
        host(1920, 1080, 1.0),
        builtin::catalog().expect("catalogue"),
    );
    let request = FingerprintRequest::default();
    let mut number = 0u32;
    for _ in 0..100 {
        let draw = || -> Result<_, GenerateError> {
            number += 1;
            let mut seed = [0u8; 32];
            seed[..4].copy_from_slice(&number.to_le_bytes());
            generate(
                &request,
                &Seed::from_bytes(seed),
                catalog,
                false,
                Some(&host),
            )
        };
        let model = distinct(draw, |_| Twins::default()).expect("model");
        let screen = &model.device.screens[0];
        assert_eq!(model.showing, Showing::Whole);
        assert_eq!(f64::from(screen.width) * screen.dpr, 1920.0, "{screen:?}");
    }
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

#[test]
fn a_window_on_a_larger_screen_is_not_maximised() {
    let mut larger = 0;
    for n in 0..200u8 {
        let catalog = builtin::catalog().expect("catalogue");
        let (seed, host) = (Seed::from_bytes([n; 32]), host(1920, 1080, 1.0));
        let request = FingerprintRequest::default();
        let model = generate(&request, &seed, catalog, false, Some(&host)).expect("model");
        let screen = &model.device.screens[0];
        let window = model.device.window.expect("window");
        let right = f64::from(window.x + window.width as i32) * screen.dpr;
        let bottom = f64::from(window.y + window.height as i32) * screen.dpr;
        assert!(right <= 1922.0 && bottom <= 1034.0, "{screen:?} {window:?}");
        assert_eq!(window.maximized, model.showing != Showing::Larger);
        if window.maximized {
            let size = (window.width, window.height);
            assert_eq!(size, (screen.avail_width, screen.avail_height));
        }
        larger += usize::from(!window.maximized);
    }
    assert!((10..50).contains(&larger), "{larger}");
}

#[test]
fn a_laptop_at_125_percent_is_not_shown_without_scaling() {
    // Its taskbar is higher than the one of a screen at 100 %: a maximised window would end too early.
    let (host, catalog) = (
        host(1536, 864, 1.25),
        builtin::catalog().expect("catalogue"),
    );
    for n in 0..200u8 {
        let request = FingerprintRequest::default();
        let seed = Seed::from_bytes([n; 32]);
        let model = generate(&request, &seed, catalog, false, Some(&host)).expect("model");
        let screen = &model.device.screens[0];
        if model.showing == Showing::Whole {
            assert!([1.25, 1.5].contains(&screen.dpr), "{screen:?}");
        }
    }
}
