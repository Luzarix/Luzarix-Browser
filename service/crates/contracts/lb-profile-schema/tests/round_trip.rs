//! Serde round trips of the examples, defaults of a minimal profile, and rejection of unknown fields and bad values.

mod support;

use lb_profile_schema::device::battery::Battery;
use lb_profile_schema::geolocation::{Geolocation, GeolocationMode};
use lb_profile_schema::network::WebRtcMode;
use lb_profile_schema::start::WindowMode;
use lb_profile_schema::{EngineVersion, Profile, ProfileState, Seed, ValidationReport};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use support::{Kind, examples, validator_for};

fn round_trip<T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug>(
    json: &Value,
) -> Value {
    let first: T = serde_json::from_value(json.clone()).expect("parses");
    let written = serde_json::to_value(&first).expect("serialises");
    let second: T = serde_json::from_value(written.clone()).expect("parses again");
    assert_eq!(first, second);
    written
}

#[test]
fn examples_survive_a_round_trip_and_stay_valid() {
    for example in examples() {
        let written = match example.kind {
            Kind::Profile => round_trip::<Profile>(&example.json),
            Kind::State => round_trip::<ProfileState>(&example.json),
            Kind::Report => round_trip::<ValidationReport>(&example.json),
        };
        assert!(
            validator_for(example.kind).is_valid(&written),
            "{}",
            example.name
        );
    }
}

fn example(name: &str) -> Value {
    examples()
        .into_iter()
        .find(|e| e.name == name)
        .map(|e| e.json)
        .expect("example exists")
}

fn parse(json: Value) -> Result<Profile, serde_json::Error> {
    serde_json::from_value(json)
}

#[test]
fn a_minimal_profile_gets_the_documented_defaults() {
    let profile = parse(example("profile-minimal.json")).expect("parses");
    assert_eq!(profile.revision, 0);
    assert!(profile.start.restore_session);
    assert_eq!(profile.start.window_mode, WindowMode::Offscreen);
    assert_eq!(profile.network.webrtc, WebRtcMode::Auto);
    assert!(profile.network.route.is_direct());
    assert!(profile.locale.languages.is_auto() && profile.locale.timezone.is_auto());
    assert_eq!(
        profile.locale.geolocation,
        Geolocation::Mode(GeolocationMode::Auto)
    );
    assert!(profile.device.keyboard.is_auto());
    assert!(matches!(profile.device.battery, Battery::Absent(_)));
    assert_eq!(profile.device.os.bitness, 64);
    assert_eq!(profile.device.screens[0].color_depth, 24);
    assert!(!profile.automation.cdp);
}

#[test]
fn pinned_values_are_read_as_values() {
    let profile = parse(example("profile-macos-laptop.json")).expect("parses");
    let languages = profile.locale.languages.value().expect("pinned languages");
    assert_eq!(languages.0[0].0, "en-GB");
    assert!(matches!(profile.locale.geolocation, Geolocation::Fixed(c) if c.accuracy_m == 35.0));
    assert!(matches!(profile.device.battery, Battery::Present(b) if b.level_percent == 82));
}

#[test]
fn retired_noise_switches_of_older_profiles_are_read_and_never_written() {
    let plain = parse(example("profile-minimal.json")).expect("parses");
    let mut old = example("profile-minimal.json");
    let noise = old["noise"].as_object_mut().expect("noise");
    for switch in ["canvas", "webgl", "audio", "client_rects"] {
        noise.insert(switch.into(), true.into());
    }
    let read = parse(old).expect("an older profile parses");
    assert_eq!(read, plain, "the switches change nothing");
    let written = serde_json::to_value(&read).expect("json");
    let fields: Vec<&String> = written["noise"]
        .as_object()
        .expect("noise")
        .keys()
        .collect();
    assert_eq!(fields, ["seed"]);
}

#[test]
fn unknown_fields_are_rejected_at_every_level() {
    let paths: [&[&str]; 6] = [
        &[],
        &["device"],
        &["device", "os"],
        &["noise"],
        &["start"],
        &["network"],
    ];
    for path in paths {
        let mut json = example("profile-windows11-desktop.json");
        let mut target = &mut json;
        for key in path {
            target = target.get_mut(*key).expect("path exists");
        }
        target["unexpected"] = json!(1);
        assert!(
            parse(json).is_err(),
            "unknown field accepted under {path:?}"
        );
    }
    let mut json = example("profile-windows11-desktop.json");
    json["device"]["screens"][0]["unexpected"] = json!(true);
    assert!(parse(json).is_err(), "unknown field accepted in a screen");
}

#[test]
fn bad_values_are_rejected() {
    let cases = [
        ("/schema", json!("lbp/2")),
        ("/id", json!("not-a-uuid")),
        ("/noise/seed", json!("c2hvcnQ=")),
        ("/device/os/name", json!("linux")),
        ("/network/webrtc", json!("leaky")),
        ("/device/battery", json!("full")),
        ("/locale/geolocation", json!("somewhere")),
        ("/color", json!("black")),
    ];
    for (pointer, value) in cases {
        let mut json = example("profile-windows11-desktop.json");
        *json.pointer_mut(pointer).expect("pointer exists") = value;
        assert!(parse(json).is_err(), "{pointer} accepted a bad value");
    }
}

#[test]
fn the_schema_rejects_what_serde_cannot() {
    let validator = validator_for(Kind::Profile);
    let cases = [
        ("/device/cpu/cores", json!(0)),
        ("/device/screens/0/dpr", json!(9)),
        ("/name", json!("")),
        ("/locale/timezone", json!("Mars/Olympus Mons")),
        ("/device/keyboard", json!("english")),
        ("/labels", json!({ "Bad Key": "x" })),
    ];
    for (pointer, value) in cases {
        let mut json = example("profile-windows11-desktop.json");
        *json.pointer_mut(pointer).expect("pointer exists") = value;
        assert!(!validator.is_valid(&json), "schema accepted {pointer}");
    }
}

#[test]
fn seeds_and_engine_versions_parse_strictly() {
    let seed = Seed::from_bytes([7; Seed::LEN]);
    assert_eq!(Seed::from_base64(&seed.to_base64()), Ok(seed));
    assert!(Seed::from_base64("AAAA").is_err());
    assert!(Seed::from_base64("not base64!").is_err());
    let version = EngineVersion("158.0.8127.107".into());
    assert_eq!(version.parts(), Some([158, 0, 8127, 107]));
    assert_eq!(EngineVersion("158.0".into()).parts(), None);
    assert_eq!(EngineVersion("1.2.3.4.5".into()).parts(), None);
}
