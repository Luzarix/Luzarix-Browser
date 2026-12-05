//! A WebCodecs page that decodes a stream of the service in headless Chrome and posts what it decoded: served from
//! memory by a tiny HTTP server of the test (its own Chrome profile in a temp folder). Chrome runs in a job object
//! of the test process, so it ends with the test even when the test crashes.

use std::ffi::OsStr;
use std::time::Duration;

use lb_platform::process_group::ProcessGroup;
use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;

const PAGE: &str = r#"<!doctype html><meta charset="utf-8"><title>stream</title><script>
const result = {decoded: 0, width: 0, height: 0, codec: "", errors: []};
let reported = false;
function report() {
  if (reported) return;
  reported = true;
  fetch("/result", {method: "POST", body: JSON.stringify(result)});
}
const decoder = new VideoDecoder({
  output(frame) {
    result.decoded++;
    result.width = frame.displayWidth;
    result.height = frame.displayHeight;
    frame.close();
    if (result.decoded === 15) report();
  },
  error(e) { result.errors.push(String(e)); report(); },
});
const socket = new WebSocket(URL_OF_STREAM);
socket.binaryType = "arraybuffer";
socket.onmessage = (event) => {
  if (typeof event.data === "string") {
    const config = JSON.parse(event.data);
    result.codec = config.codec;
    decoder.configure({codec: config.codec, codedWidth: config.width, codedHeight: config.height,
      optimizeForLatency: true});
    return;
  }
  const view = new DataView(event.data);
  decoder.decode(new EncodedVideoChunk({
    type: (view.getUint8(1) & 1) === 1 ? "key" : "delta",
    timestamp: Number(view.getBigUint64(8, true)),
    data: new Uint8Array(event.data, 16),
  }));
};
socket.onerror = () => { result.errors.push("websocket error"); report(); };
setTimeout(() => { result.errors.push("timeout"); report(); }, 60000);
</script>"#;

/// Opens the page for `stream_url` in Chrome at `chrome`; returns the page's report (or panics after `limit`).
pub async fn decode_in_chrome(chrome: &OsStr, stream_url: &str, limit: Duration) -> Value {
    let page = PAGE.replace(
        "URL_OF_STREAM",
        &serde_json::to_string(stream_url).expect("url"),
    );
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("page server");
    let address = listener.local_addr().expect("address");
    let (reports, mut received) = mpsc::channel(1);
    tokio::spawn(async move {
        while let Ok((socket, _)) = listener.accept().await {
            tokio::spawn(answer(socket, page.clone(), reports.clone()));
        }
    });
    let profile = std::env::temp_dir().join(format!("lb-webcodecs-{}", std::process::id()));
    let mut browser = std::process::Command::new(chrome)
        .args([
            "--headless=new",
            "--no-sandbox",
            "--no-first-run",
            "--use-angle=d3d11",
        ])
        .arg(format!("--user-data-dir={}", profile.display()))
        .arg(format!("http://{address}/"))
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("start chrome");
    let group = ProcessGroup::new().expect("a job object");
    group.assign(&browser).expect("chrome in the job");
    let report = tokio::time::timeout(limit, received.recv()).await;
    let _ = browser.kill();
    let _ = browser.wait();
    drop(group);
    let _ = std::fs::remove_dir_all(&profile);
    report
        .expect("the page reported in time")
        .expect("a report")
}

/// One HTTP request: the page for `GET /`, the report for `POST /result`.
async fn answer(mut socket: TcpStream, page: String, reports: mpsc::Sender<Value>) {
    let mut request = Vec::new();
    let mut chunk = [0u8; 4096];
    let body_start = loop {
        let Ok(read) = socket.read(&mut chunk).await else {
            return;
        };
        if read == 0 {
            return;
        }
        request.extend_from_slice(&chunk[..read]);
        if let Some(at) = request.windows(4).position(|w| w == b"\r\n\r\n") {
            break at + 4;
        }
    };
    let head = String::from_utf8_lossy(&request[..body_start]).to_string();
    let length = head
        .lines()
        .find_map(|line| {
            line.to_ascii_lowercase()
                .strip_prefix("content-length:")
                .map(|v| v.trim().to_string())
        })
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0);
    while request.len() < body_start + length {
        let Ok(read) = socket.read(&mut chunk).await else {
            return;
        };
        if read == 0 {
            break;
        }
        request.extend_from_slice(&chunk[..read]);
    }
    let body = if head.starts_with("POST /result") {
        if let Ok(report) = serde_json::from_slice(&request[body_start..]) {
            let _ = reports.send(report).await;
        }
        String::new()
    } else {
        page
    };
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = socket.write_all(response.as_bytes()).await;
}
