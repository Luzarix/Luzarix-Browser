//! A bulk import: 1000 lines in one call, each rejected line reported with its number and reason (not a proxy,
//! already listed — in the file or before), passwords kept in the secrets only.

mod support;

use std::time::Instant;

use serde_json::json;
use support::setup;

fn lines() -> String {
    let mut text = String::from("# exported list\n\n");
    for n in 0..1000u32 {
        let line = match n % 100 {
            7 => "not a proxy".to_string(),
            13 => format!("203.0.113.{}:0", n % 250),
            21 => format!("gopher://198.51.100.1:{}", 1000 + n),
            42 => "203.0.113.1:2000:user:pass".to_string(),
            _ if n % 2 == 0 => format!("socks5://u{n}:p{n}@198.51.100.{}:{}", n % 250, 1000 + n),
            _ => format!("203.0.113.{}:{}:user{n}:pass{n}", n % 250, 2000 + n),
        };
        text.push_str(&line);
        text.push('\n');
    }
    text
}

/// 30 malformed lines with their reasons and 9 repeats of one line; numbers count every line from 1.
fn assert_report(skipped: &[serde_json::Value]) {
    let reasons: Vec<&str> = skipped
        .iter()
        .map(|s| s["reason"].as_str().unwrap_or_default())
        .collect();
    assert_eq!(skipped.len(), 30 + 9, "{reasons:?}");
    assert!(reasons.iter().any(|r| r.contains("not host:port")));
    assert!(reasons.iter().any(|r| r.contains("port")));
    assert!(reasons.iter().any(|r| r.contains("unknown protocol")));
    let repeats = reasons.iter().filter(|r| **r == "already in the list");
    assert_eq!(repeats.count(), 9);
    assert_eq!(
        skipped[0]["line"],
        3 + 7,
        "comments and blank lines are counted"
    );
}

#[tokio::test]
async fn a_thousand_lines_import_with_a_report_of_rejected_ones() {
    let setup = setup("proxy-import");
    let mut client = setup.client("manager", &[]).await;
    let started = Instant::now();
    let imported = client
        .call(
            1,
            "proxies.import",
            json!({"text": lines(), "default_protocol": "http", "tags": ["bulk"]}),
        )
        .await;
    let result = &imported["result"];
    let skipped = result["skipped"].as_array().expect("skipped");
    assert_report(skipped);
    assert_eq!(result["added"].as_array().expect("added").len(), 1000 - 39);
    assert!(started.elapsed().as_secs() < 30, "{:?}", started.elapsed());
    assert!(!imported.to_string().contains("pass0") && !imported.to_string().contains("p100"));
    let again = client
        .call(
            2,
            "proxies.import",
            json!({"text": "socks5://u0:p0@198.51.100.0:1000\n"}),
        )
        .await;
    assert_eq!(
        again["result"]["skipped"][0]["reason"],
        "already in the list"
    );
    let listed = client
        .call(3, "proxies.list", json!({"tags": ["bulk"], "limit": 1}))
        .await;
    assert_eq!(listed["result"]["total"], 961);
    assert_eq!(listed["result"]["proxies"][0]["has_password"], true);
}
