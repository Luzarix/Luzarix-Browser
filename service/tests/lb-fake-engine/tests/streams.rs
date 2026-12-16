//! Video streams through the service on the fake engine (WU-B4-05): a WebSocket viewer gets `config`, then H.264
//! units from a key frame on; a wrong token is refused; a file target holds an Annex-B stream; `stream.stop` answers
//! the totals. With `LB_TEST_CHROME` naming a Chrome executable, a WebCodecs page decodes the stream as well.

#![cfg(windows)]

mod support;

use std::time::Duration;

use futures_util::StreamExt;
use lb_encoder::EncodedUnit;
use lb_encoder::annexb::{NAL_IDR, NAL_SPS, nal_types, picture_count};
use lb_encoder::packetizer::parse_unit_message;
use serde_json::{Value, json};
use support::{Client, client, service, wait_states};
use tokio_tungstenite::tungstenite::Message;

/// A running profile `name`; returns the clients (events, calls).
async fn running(test: &str, name: &str) -> (lb_server::Server, Client) {
    lb_platform::crash_report::install();
    let (_service, server) = service(test);
    let mut events = client(&server, &["profile.state"]).await;
    let mut calls = client(&server, &[]).await;
    calls
        .call(1, "profiles.create", json!({"meta": {"name": name}}))
        .await;
    calls
        .call(2, "profiles.start", json!({"profile": name}))
        .await;
    wait_states(&mut events, "running", 1, Duration::from_secs(60)).await;
    (server, calls)
}

type Socket =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

/// The next message of a viewer (20 s at most).
async fn next(socket: &mut Socket) -> Message {
    let message = tokio::time::timeout(Duration::from_secs(20), socket.next()).await;
    message
        .expect("a message in time")
        .expect("open")
        .expect("valid")
}

/// A call of the stream group: opening and releasing a hardware encoder may take seconds under load.
async fn call(calls: &mut Client, id: u64, method: &str, params: Value) -> Value {
    calls
        .send(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))
        .await;
    calls.receive_within(Duration::from_secs(30)).await
}

/// A viewer of `url`: its first message (`config`) and its first `count` units.
async fn watch(url: &str, count: usize) -> (Value, Vec<(u32, EncodedUnit)>) {
    let (mut socket, _) = tokio_tungstenite::connect_async(url).await.expect("viewer");
    let Message::Text(config) = next(&mut socket).await else {
        panic!("config first");
    };
    let config: Value = serde_json::from_str(config.as_str()).expect("json");
    let mut units = Vec::new();
    while units.len() < count {
        if let Message::Binary(bytes) = next(&mut socket).await {
            units.push(parse_unit_message(&bytes).expect("a unit message"));
        }
    }
    (config, units)
}

/// Waits until the stream file holds `count` coded pictures (opening an encoder takes a second or more; 30 s at
/// most).
async fn wait_for_pictures(path: &std::path::Path, count: usize) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
    while tokio::time::Instant::now() < deadline {
        let written = std::fs::read(path).unwrap_or_default();
        if picture_count(&written) >= count {
            return;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

async fn start(calls: &mut Client, params: Value) -> Value {
    let started = call(calls, 10, "stream.start", params).await;
    assert!(started.get("result").is_some(), "{started}");
    started["result"].clone()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_viewer_gets_config_and_units_from_a_key_frame() {
    let (_server, mut calls) = running("stream-viewer", "S-1").await;
    let handle = start(
        &mut calls,
        json!({"profile": "S-1", "fps": 30, "max_size": {"width": 320, "height": 240}}),
    )
    .await;
    let url = handle["url"].as_str().expect("a WebSocket URL").to_string();
    assert!(url.starts_with("ws://127.0.0.1:"), "{url}");
    let refused = tokio_tungstenite::connect_async(url.replace("token=", "token=x")).await;
    assert!(refused.is_err(), "a wrong token is refused");
    let (config, units) = watch(&url, 10).await;
    assert!(
        config["codec"]
            .as_str()
            .is_some_and(|c| c.starts_with("avc1.")),
        "{config}"
    );
    assert_eq!(
        (config["width"].as_u64(), config["height"].as_u64()),
        (Some(320), Some(240))
    );
    assert!(units[0].1.key, "the viewer starts at a key frame");
    let types = nal_types(&units[0].1.data);
    assert!(
        types.contains(&NAL_SPS) && types.contains(&NAL_IDR),
        "{types:?}"
    );
    let stopped = call(
        &mut calls,
        11,
        "stream.stop",
        json!({"profile": "S-1", "stream": handle["stream"]}),
    )
    .await;
    assert!(
        stopped["result"]["frames"].as_u64() >= Some(10),
        "{stopped}"
    );
    let again = call(
        &mut calls,
        12,
        "stream.stop",
        json!({"profile": "S-1", "stream": handle["stream"]}),
    )
    .await;
    assert_eq!(again["error"]["data"]["kind"], "not_found", "{again}");
}

fn assert_parameter_sets_first(written: &[u8]) {
    let types = nal_types(written);
    let first = |kind: u8| types.iter().position(|t| *t == kind);
    assert!(
        first(NAL_SPS).is_some() && first(NAL_SPS) < first(NAL_IDR),
        "parameter sets before the first key picture: {:?}",
        &types[..types.len().min(8)]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_file_target_holds_an_annex_b_stream() {
    let (_server, mut calls) = running("stream-file", "S-2").await;
    let path = std::env::temp_dir().join(format!("lb-stream-{}.h264", std::process::id()));
    let handle = start(
        &mut calls,
        json!({"profile": "S-2", "fps": 30, "max_size": {"width": 320, "height": 240},
            "to": {"file": path.to_string_lossy()}}),
    )
    .await;
    assert!(handle.get("url").is_none(), "{handle}");
    wait_for_pictures(&path, 10).await;
    let stopped = call(
        &mut calls,
        11,
        "stream.stop",
        json!({"profile": "S-2", "stream": handle["stream"]}),
    )
    .await;
    let written = std::fs::read(&path).expect("the stream file");
    let _ = std::fs::remove_file(&path);
    assert!(
        stopped["result"]["frames"].as_u64() >= Some(10),
        "{stopped}: the file holds {} pictures in {} bytes",
        picture_count(&written),
        written.len()
    );
    assert_parameter_sets_first(&written);
    let relative = call(
        &mut calls,
        12,
        "stream.start",
        json!({"profile": "S-2", "to": {"file": "out.h264"}}),
    )
    .await;
    assert_eq!(
        relative["error"]["data"]["kind"], "invalid_params",
        "{relative}"
    );
    let hevc = call(
        &mut calls,
        13,
        "stream.start",
        json!({"profile": "S-2", "codec": "hevc"}),
    )
    .await;
    assert_eq!(hevc["error"]["data"]["kind"], "not_supported", "{hevc}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_webcodecs_page_decodes_the_stream() {
    let Some(chrome) = std::env::var_os("LB_TEST_CHROME") else {
        eprintln!("skipped: set LB_TEST_CHROME to a chrome.exe");
        return;
    };
    let (_server, mut calls) = running("stream-webcodecs", "S-3").await;
    let handle = start(&mut calls, json!({"profile": "S-3", "fps": 30})).await;
    let url = handle["url"].as_str().expect("url");
    let result = support::webcodecs::decode_in_chrome(&chrome, url, Duration::from_secs(90)).await;
    assert_eq!(result["errors"], json!([]), "{result}");
    assert!(result["decoded"].as_u64() >= Some(15), "{result}");
    assert_eq!(
        (result["width"].as_u64(), result["height"].as_u64()),
        (Some(640), Some(360))
    );
}
