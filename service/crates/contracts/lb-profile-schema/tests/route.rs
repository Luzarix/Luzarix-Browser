//! The way of a profile to the internet as it is written: directly, through a proxy or through Tor, never two of them.

mod support;

use lb_profile_schema::Profile;
use lb_profile_schema::network::{Route, WebRtcMode};
use serde_json::{Value, json};
use support::{Kind, examples, validator_for};

const PROXY: &str = "6f1f6d3c-8a52-4a35-9f0e-3c1f0a7b9d11";

/// A complete profile with these network settings.
fn profile(network: Value) -> Value {
    let all = examples().into_iter();
    let mut minimal = all.filter(|example| example.name == "profile-minimal.json");
    let mut json = minimal.next().expect("the example").json;
    json["network"] = network;
    json
}

fn read(network: Value) -> Result<Profile, serde_json::Error> {
    serde_json::from_value(profile(network))
}

fn written(network: Value) -> Value {
    let profile = read(network).expect("reads");
    let json = serde_json::to_value(&profile).expect("writes");
    let again: Profile = serde_json::from_value(json.clone()).expect("reads again");
    assert_eq!(again, profile);
    assert!(validator_for(Kind::Profile).is_valid(&json), "{json}");
    json["network"].clone()
}

#[test]
fn tor_and_its_country_are_kept() {
    assert_eq!(written(json!({"tor": {}}))["tor"], json!({}));
    let german = written(json!({"tor": {"country": "DE"}, "webrtc": "disabled"}));
    assert_eq!(german["tor"], json!({"country": "DE"}));
    assert_eq!(german["webrtc"], "disabled");
    assert!(german.get("proxy").is_none(), "{german}");
    let route = read(json!({"tor": {}})).expect("reads").network.route;
    assert!(route.tor().is_some() && !route.is_direct() && route.proxy().is_none());
}

/// Profiles written before there was Tor look as they did.
#[test]
fn the_other_ways_are_written_as_before() {
    let direct = written(json!({}));
    assert!(
        direct.get("proxy").is_none() && direct.get("tor").is_none(),
        "{direct}"
    );
    let through = written(json!({"proxy": PROXY}));
    assert_eq!(through["proxy"], PROXY);
    assert!(through.get("tor").is_none(), "{through}");
}

#[test]
fn a_profile_goes_one_way_only() {
    let refused = |network: Value| {
        let error = read(network.clone()).expect_err(&network.to_string());
        error.to_string()
    };
    let both = refused(json!({"proxy": PROXY, "tor": {}}));
    assert!(both.contains("not through both"), "{both}");
    let past = refused(json!({"tor": {}, "webrtc": "direct"}));
    assert!(past.contains("WebRTC cannot go past Tor"), "{past}");
    refused(json!({"tor": {"bridge": "x"}}));
    refused(json!({"tor": true}));
    let direct = read(json!({"webrtc": "direct"})).expect("reads").network;
    assert_eq!(direct.webrtc, WebRtcMode::Direct);
}

#[test]
fn only_one_proxy_or_one_computer_is_one_address() {
    let tor = || Route::Tor(lb_profile_schema::network::TorRoute::default());
    let proxy = read(json!({"proxy": PROXY})).expect("reads").network.route;
    assert!(Route::Direct.shares_address(&Route::Direct));
    assert!(proxy.shares_address(&proxy.clone()));
    assert!(!tor().shares_address(&tor()), "circuits of its own");
    assert!(!tor().shares_address(&Route::Direct) && !proxy.shares_address(&tor()));
}
