//! `proxies.check` and `proxies.rotate` through the service: a SOCKS5 test proxy, a test IP service and the test
//! GeoIP database; the result is kept as the proxy's `last_check`, a change of health is announced, a rotation
//! link is called before the new check.

mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use lb_api::common::delivery::FilePath;
use lb_test_proxies::ProxyOptions;
use lb_test_proxies::ip_echo::ip_echo;
use lb_test_proxies::socks5::socks5_proxy;
use serde_json::json;
use support::{client, service};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// A rotation link that counts its calls.
async fn rotation_link() -> (String, Arc<AtomicUsize>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let url = format!(
        "http://{}/change-ip",
        listener.local_addr().expect("address")
    );
    let calls = Arc::new(AtomicUsize::new(0));
    let counted = calls.clone();
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let mut head = Vec::new();
            while !head.ends_with(b"\r\n\r\n") {
                let Ok(byte) = stream.read_u8().await else {
                    break;
                };
                head.push(byte);
            }
            counted.fetch_add(1, Ordering::SeqCst);
            let _ = stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok")
                .await;
        }
    });
    (url, calls)
}

/// The caller's own service tells the exit instead of the settings' one; an address that is not a URL is refused.
async fn asked_through_a_chosen_service(calls: &mut support::Client, url: &str) {
    let other = ip_echo("192.0.2.11").await;
    let service = format!("http://127.0.0.1:{}/", other.address.port());
    let checked = calls
        .call(7, "proxies.check", json!({"url": url, "service": service}))
        .await;
    assert_eq!(
        checked["result"]["exit"]["ips"],
        json!(["192.0.2.11"]),
        "{checked}"
    );
    let wrong = calls
        .call(8, "proxies.check", json!({"url": url, "service": "ipify"}))
        .await;
    assert_eq!(wrong["error"]["data"]["kind"], "invalid_params");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_checked_proxy_keeps_its_result_and_rotates() {
    let (service, server) = service("proxy-checks");
    let echo = ip_echo("192.0.2.10").await;
    let proxy = socks5_proxy(ProxyOptions::default()).await;
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../crates/io/lb-geo/tests/fixtures/city-test.mmdb");
    let mut settings = service.settings();
    settings.ip_check_services = vec![format!("http://127.0.0.1:{}/", echo.address.port())];
    settings.geoip_database = Some(FilePath(fixture.to_string_lossy().into_owned()));
    service.set_settings(settings).expect("settings");
    let mut events = client(&server, &["proxy.health"]).await;
    let mut calls = client(&server, &[]).await;
    let (link, rotations) = rotation_link().await;
    let url = format!("socks5://127.0.0.1:{}", proxy.address.port());
    let added = calls
        .call(1, "proxies.add", json!({"url": url, "rotate_url": link}))
        .await;
    let id = added["result"]["id"].clone();
    let checked = calls.call(2, "proxies.check", json!({"proxy": id})).await;
    let result = &checked["result"];
    assert_eq!(result["ok"], true, "{checked}");
    assert_eq!(result["exit"]["country"], "DE");
    assert_eq!(result["exit"]["ips"], json!(["192.0.2.10"]));
    assert_eq!(
        (result["remote_dns"].clone(), result["ipv6"].clone()),
        (json!(true), json!(false))
    );
    let health = events.receive_within(Duration::from_secs(5)).await;
    assert_eq!(
        (health["method"].clone(), health["params"]["ok"].clone()),
        (json!("proxy.health"), json!(true))
    );
    let listed = calls.call(3, "proxies.list", json!({})).await;
    assert_eq!(
        listed["result"]["proxies"][0]["last_check"]["exit"]["city"],
        "Berlin"
    );
    let rotated = calls.call(4, "proxies.rotate", json!({"proxy": id})).await;
    assert_eq!(rotated["result"]["ok"], true, "{rotated}");
    assert_eq!(rotations.load(Ordering::SeqCst), 1);
    let by_url = calls.call(5, "proxies.check", json!({"url": url})).await;
    assert_eq!(by_url["result"]["ok"], true);
    asked_through_a_chosen_service(&mut calls, &url).await;
    let both = calls
        .call(6, "proxies.check", json!({"proxy": id, "url": url}))
        .await;
    assert_eq!(both["error"]["data"]["kind"], "invalid_params");
}
