//! The library against a real `lbd` with the fake engine: the service starts on demand, a profile starts, its frames
//! arrive in a ring and the input of a view reaches the page. `lbd` and `lb-fake-engine` come from
//! `cargo build --workspace` (or `LB_LBD`, `LB_ENGINE_EXECUTABLE`); without them the test says so and passes, except
//! in CI (the variable `CI`), where it fails.

#![cfg(windows)]

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use luzarix_browser::api::common::selectors::ProfileSelector;
use luzarix_browser::api::events::profile::ProfileStateChanged;
use luzarix_browser::api::methods::frames::open::{FramesKind, FramesOpen, FramesOpenParams};
use luzarix_browser::api::methods::profiles::info::RunStatus;
use luzarix_browser::frames::FrameReader;
use luzarix_browser::screen::{Button, Modifiers, Point, ScreenInput};
use luzarix_browser::view::{Geometry, forward};
use luzarix_browser::{Browser, CallError, Events};
use serde_json::{Value, json};

const LIMIT: Duration = Duration::from_secs(60);

/// The program `variable` names, else the one built into the same target folder as this test (cargo versions differ in
/// how deep below it they put tests).
fn program(variable: &str, name: &str) -> Option<PathBuf> {
    if let Some(path) = std::env::var_os(variable) {
        return Some(path.into());
    }
    let test = std::env::current_exe().ok()?;
    let mut folders = test.ancestors().skip(1).take(6);
    folders.find_map(|folder| {
        let path = folder.join(format!("{name}.exe"));
        path.is_file().then_some(path)
    })
}

/// An own data folder and endpoint for the service this test starts; `None` without its programs.
fn environment() -> Option<PathBuf> {
    let lbd = program("LB_LBD", "lbd")?;
    let engine = program("LB_ENGINE_EXECUTABLE", "lb-fake-engine")?;
    let id = std::process::id();
    let data = std::env::temp_dir().join(format!("lb-rust-client-{id}"));
    let _ = std::fs::remove_dir_all(&data);
    let endpoint = format!(r"\\.\pipe\lb-rust-client-{id}");
    // SAFETY: the only test of this process, before any other thread exists.
    unsafe {
        std::env::set_var("LB_DATA_DIR", &data);
        std::env::set_var("LB_API_ENDPOINT", endpoint);
        std::env::set_var("LB_LBD", lbd);
        std::env::set_var("LB_ENGINE_EXECUTABLE", engine);
        std::env::set_var("LB_QUIET_SECONDS", "30");
        std::env::set_var("LB_GEO_OFFLINE", "1");
    }
    Some(data)
}

#[test]
fn a_program_views_a_page_and_sends_it_input() {
    let Some(data) = environment() else {
        assert!(
            std::env::var_os("CI").is_none(),
            "lbd and lb-fake-engine are not built"
        );
        eprintln!("skipped: build lbd and lb-fake-engine first (cargo build --workspace)");
        return;
    };
    let runtime = tokio::runtime::Runtime::new().expect("runtime");
    runtime.block_on(async {
        assert!(
            luzarix_browser::connect_running("test/1.0", &[])
                .await
                .is_err(),
            "no service yet"
        );
        let (browser, events) = luzarix_browser::connect("test/1.0", &["profile.*"])
            .await
            .expect("lbd starts on demand");
        scenario(&browser, events).await;
        let stop = json!({"stop_profiles": true});
        browser
            .raw("service.shutdown", stop)
            .await
            .expect("shutdown");
    });
    let _ = std::fs::remove_dir_all(data);
}

async fn scenario(browser: &Browser, mut events: Events) {
    assert_eq!(browser.hello()["version"], "1.0");
    let created = json!({"meta": {"name": "View"}});
    browser
        .raw("profiles.create", created)
        .await
        .expect("create");
    let missing = browser
        .raw("profiles.get", json!({"profile": "none"}))
        .await;
    assert!(matches!(missing, Err(CallError::Api(_))), "{missing:?}");
    start(browser, &mut events).await;

    let profile = ProfileSelector("View".into());
    let open = FramesOpenParams {
        profile: profile.clone(),
        page: None,
        kind: FramesKind::Ring,
        max_fps: Some(30),
        max_size: None,
    };
    let delivery = browser.call::<FramesOpen>(&open).await.expect("frames");
    let geometry = first_frame(&delivery.name);
    click_and_type(browser, profile, geometry).await;
}

async fn start(browser: &Browser, events: &mut Events) {
    let target = json!({"profile": "View"});
    browser.raw("profiles.start", target).await.expect("start");
    let running = events.wait(|state: &ProfileStateChanged| state.status == RunStatus::Running);
    let state = tokio::time::timeout(LIMIT, running).await.expect("in time");
    assert!(state.is_some(), "the profile runs");
}

/// What a view of the ring's first frame, shown at double size, knows.
fn first_frame(ring: &str) -> Geometry {
    let mut reader = FrameReader::open(ring).expect("ring");
    reader.register(false).expect("a consumer entry");
    let mut pixels = Vec::new();
    for _ in 0..100 {
        reader.wait(Duration::from_millis(100));
        if let Some(frame) = reader.read(&mut pixels) {
            assert!(reader.textures().is_none());
            assert_eq!(pixels.len(), (frame.stride * frame.height) as usize);
            let mut geometry = Geometry {
                view: (frame.width * 2, frame.height * 2),
                ..Geometry::default()
            };
            geometry.show(&frame);
            return geometry;
        }
    }
    panic!("no frame in {ring}");
}

/// A click, a wheel notch and a key of a view reach the page as the profile's input.
async fn click_and_type(browser: &Browser, profile: ProfileSelector, geometry: Geometry) {
    let (sender, receiver) = tokio::sync::mpsc::unbounded_channel();
    let held = Modifiers::default();
    let at = Point { x: 200, y: 100 };
    for event in [
        ScreenInput::Down(at, Button::Left, 1, held),
        ScreenInput::Up(at, Button::Left, held),
        ScreenInput::Wheel(at, 0.0, 100.0, held),
        ScreenInput::Key(true, "KeyA", held),
    ] {
        sender.send(event).expect("queued");
    }
    drop(sender);
    let geometry = Arc::new(Mutex::new(geometry));
    forward(browser.clone(), profile, None, geometry, receiver).await;

    let ask = json!({"profile": "View", "expression": "fake:inputs"});
    let answer: Value = browser.raw("script.evaluate", ask).await.expect("inputs");
    let sent = &answer["value"];
    for (step, expected) in [
        (
            "/0/params/event",
            json!({"action": "down", "x": 100.0, "y": 50.0}),
        ),
        (
            "/1/params/event",
            json!({"action": "up", "x": 100.0, "y": 50.0}),
        ),
        ("/3/params/event", json!({"action": "down", "code": "KeyA"})),
    ] {
        let event = sent.pointer(step).unwrap_or(&Value::Null);
        for (name, value) in expected.as_object().expect("fields") {
            assert!(same(&event[name], value), "{step} {name} in {answer}");
        }
    }
    // A mouse's wheel turns by one notch, the touchpad of a laptop by many small steps.
    let turned: f64 = sent[2]["params"]["events"]
        .as_array()
        .expect("a schedule")
        .iter()
        .map(|timed| &timed["event"])
        .filter(|event| event["kind"] == "wheel")
        .inspect(|event| {
            let there = same(&event["x"], &json!(100.0)) && same(&event["y"], &json!(50.0));
            assert!(there, "the wheel elsewhere in {answer}");
        })
        .filter_map(|event| event["delta_y"].as_f64())
        .sum();
    assert!((turned - 100.0).abs() < 1.0, "turned {turned} in {answer}");
}

/// Equal values; a whole number may be written with or without its fraction.
fn same(left: &Value, right: &Value) -> bool {
    match (left.as_f64(), right.as_f64()) {
        (Some(left), Some(right)) => (left - right).abs() < f64::EPSILON,
        _ => left == right,
    }
}
