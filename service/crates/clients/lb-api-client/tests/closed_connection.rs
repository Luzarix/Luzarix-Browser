//! Calls on a connection the service has closed fail at once instead of waiting for good.

use std::time::Duration;

use lb_api_client::{ApiClient, CallError};
use serde_json::json;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, DuplexStream};
use tokio::time::timeout;

async fn connected() -> (ApiClient, BufReader<DuplexStream>) {
    let (ours, service) = tokio::io::duplex(64 * 1024);
    let mut service = BufReader::new(service);
    let answer = json!({"jsonrpc": "2.0", "id": 1, "result": {}});
    service
        .write_all(format!("{answer}\n").as_bytes())
        .await
        .expect("written");
    let client = ApiClient::hello(ours, "test", &[])
        .await
        .expect("a session");
    service.read_line(&mut String::new()).await.expect("a line"); // session.hello
    (client, service)
}

#[tokio::test(start_paused = true)]
async fn calls_end_with_the_connection() {
    let (client, mut service) = connected().await;
    let early = async {
        service.read_line(&mut String::new()).await.expect("a line");
        drop(service);
    };
    let (first, ()) = tokio::join!(client.raw("profiles.list", json!({})), early);
    assert!(matches!(first, Err(CallError::Io(_))));
    let later = client.raw("profiles.list", json!({}));
    let later = timeout(Duration::from_secs(5), later).await;
    assert!(matches!(later, Ok(Err(CallError::Io(_)))));
}
