//! Calls to an engine that goes away: they fail at once, whether they waited already or come after its end.

use std::time::Duration;

use lb_api::ErrorKind;
use lb_engine_link::{EngineLink, accept};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, DuplexStream};
use tokio::time::{Instant, sleep};

const TOKEN: &str = "token";

/// A link and the engine's end of its channel, after the greeting.
async fn connected() -> (EngineLink, BufReader<DuplexStream>) {
    let (ours, engine) = tokio::io::duplex(64 * 1024);
    let mut engine = BufReader::new(engine);
    let hello = json!({"jsonrpc": "2.0", "id": 1, "method": "host.hello", "params": {
        "token": TOKEN, "pid": 7, "engine_version": "159.0.8154.113", "versions": ["1.0"], "capabilities": []}});
    let ready = json!({"jsonrpc": "2.0", "method": "host.ready", "params": {}});
    engine
        .write_all(format!("{hello}\n{ready}\n").as_bytes())
        .await
        .expect("written");
    let (link, _, _) = accept(ours, TOKEN, Some(7)).await.expect("a link");
    engine.read_line(&mut String::new()).await.expect("a line"); // our answer to the greeting
    (link, engine)
}

#[tokio::test(start_paused = true)]
async fn an_answer_reaches_its_call() {
    let (link, mut engine) = connected().await;
    let call = tokio::spawn(async move { link.call_raw("pages.list", json!({})).await });
    let mut line = String::new();
    engine.read_line(&mut line).await.expect("a line");
    let request: Value = serde_json::from_str(&line).expect("JSON");
    let answer = json!({"jsonrpc": "2.0", "id": request["id"], "result": {"pages": []}});
    engine
        .write_all(format!("{answer}\n").as_bytes())
        .await
        .expect("written");
    assert_eq!(
        call.await.expect("ended").expect("answered"),
        json!({"pages": []})
    );
}

#[tokio::test(start_paused = true)]
async fn calls_to_an_engine_that_goes_fail_at_once() {
    let (link, mut engine) = connected().await;
    let begun = Instant::now();
    let same = link.clone();
    let early = tokio::spawn(async move { same.call_raw("pages.navigate", json!({})).await });
    engine.read_line(&mut String::new()).await.expect("a line");
    drop(engine);
    let error = early.await.expect("ended").expect_err("no engine");
    assert_eq!(error.data.kind, ErrorKind::EngineUnavailable);
    sleep(Duration::from_millis(10)).await;
    let late = link.call_raw("pages.navigate", json!({})).await;
    assert_eq!(
        late.expect_err("no engine").data.kind,
        ErrorKind::EngineUnavailable
    );
    assert!(begun.elapsed() < Duration::from_secs(1));
}

#[tokio::test(start_paused = true)]
async fn a_silent_engine_is_given_its_time() {
    let (link, _engine) = connected().await;
    let begun = Instant::now();
    let error = link
        .call_raw("pages.navigate", json!({}))
        .await
        .expect_err("silent");
    assert_eq!(error.data.kind, ErrorKind::Timeout);
    assert_eq!(begun.elapsed(), lb_engine_link::CALL_TIMEOUT);
}
