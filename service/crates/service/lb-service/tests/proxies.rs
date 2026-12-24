//! Proxies over the API: passwords in the secrets, profiles that use a proxy, detach, import; service settings.

mod support;

use lb_api::methods::proxies::info::ProxyProtocol;
use lb_service::proxy_url::{parse_line, parse_url};
use serde_json::json;
use support::setup;

#[tokio::test]
async fn proxies_keep_passwords_secret_and_guard_their_users() {
    let setup = setup("proxies");
    let mut client = setup.client("manager", &[]).await;
    let added = client
        .call(
            1,
            "proxies.add",
            json!({"url": "socks5://ann:s3cr3t@203.0.113.5:1080", "name": "DE-1", "tags": ["de"]}),
        )
        .await;
    let proxy = added["result"].clone();
    assert_eq!(
        (proxy["protocol"].clone(), proxy["username"].clone()),
        (json!("socks5"), json!("ann"))
    );
    assert_eq!(proxy["has_password"], true);
    assert!(!proxy.to_string().contains("s3cr3t"));
    let id = proxy["id"].clone();
    let created = client
        .call(
            2,
            "profiles.create",
            json!({"meta": {"name": "Uses-Proxy"},
        "network": {"proxy": id}}),
        )
        .await;
    assert_eq!(created["result"]["profile"]["network"]["proxy"], id);
    let listed = client
        .call(3, "proxies.list", json!({"tags": ["de"]}))
        .await;
    assert_eq!(listed["result"]["proxies"][0]["used_by"], 1);
    let refused = client.call(4, "proxies.delete", json!({"proxy": id})).await;
    assert_eq!(refused["error"]["data"]["kind"], "conflict");
    let detached = client
        .call(5, "proxies.delete", json!({"proxy": id, "detach": true}))
        .await;
    assert_eq!(detached["result"], json!({}));
    let profile = client
        .call(6, "profiles.get", json!({"profile": "Uses-Proxy"}))
        .await;
    assert!(
        profile["result"]["profile"]["network"]
            .get("proxy")
            .is_none()
    );
    let disk = std::fs::read(setup.service.layout.secrets()).unwrap_or_default();
    assert!(!disk.windows(6).any(|w| w == b"s3cr3t"));
}

#[tokio::test]
async fn proxy_lists_are_imported_line_by_line() {
    let setup = setup("import");
    let mut client = setup.client("manager", &[]).await;
    let text =
        "socks5://u:p@198.51.100.1:1080\n198.51.100.2:3128:user:pass\n# comment\nnot a proxy\n";
    let imported = client
        .call(
            1,
            "proxies.import",
            json!({"text": text, "default_protocol": "http"}),
        )
        .await;
    assert_eq!(
        imported["result"]["added"].as_array().expect("added").len(),
        2
    );
    assert_eq!(imported["result"]["skipped"][0]["line"], 4);
    let with_url = client
        .call(
            2,
            "profiles.create",
            json!({"meta": {"name": "Inline"}, "proxy_url": "http://203.0.113.9:8080"}),
        )
        .await;
    assert!(with_url["result"]["profile"]["network"]["proxy"].is_string());
    let all = client.call(3, "proxies.list", json!({})).await;
    assert_eq!(all["result"]["total"], 3);
}

#[tokio::test]
async fn settings_info_and_shutdown() {
    let setup = setup("settings");
    let mut client = setup.client("manager", &[]).await;
    let settings = client.call(1, "service.settings.get", json!({})).await;
    assert_eq!(settings["result"]["pool_size"], 8);
    let mut changed = settings["result"].clone();
    changed["idle_exit_minutes"] = json!(0);
    let stored = client
        .call(2, "service.settings.set", json!({"settings": changed}))
        .await;
    assert_eq!(stored["result"]["idle_exit_minutes"], 0);
    let info = client.call(3, "service.info", json!({})).await;
    assert_eq!(info["result"]["profiles"], 0);
    let mut shutdown = setup.service.shutdown_requested();
    assert_eq!(
        client.call(4, "service.shutdown", json!({})).await["result"],
        json!({})
    );
    assert!(*shutdown.borrow_and_update());
}

#[test]
fn proxy_addresses_parse() {
    let url = parse_url("socks5://ann:p@ss@[2001:db8::1]:1080").expect("url");
    assert_eq!(
        (url.host.as_str(), url.port, url.password.as_deref()),
        ("2001:db8::1", 1080, Some("p@ss"))
    );
    let line = parse_line("203.0.113.5:3128:u:p", ProxyProtocol::Socks5).expect("line");
    assert_eq!(
        (line.protocol, line.username.as_deref()),
        (ProxyProtocol::Socks5, Some("u"))
    );
    let escaped = parse_url("http://ann%40home:p%3Aw%2F100%25@203.0.113.5:80").expect("escaped");
    assert_eq!(
        (escaped.username.as_deref(), escaped.password.as_deref()),
        (Some("ann@home"), Some("p:w/100%"))
    );
    let plain = parse_url("http://ann:50%off%zz%ff@203.0.113.5:80").expect("not escapes");
    assert_eq!(plain.password.as_deref(), Some("50%off%zz%ff"));
    assert!(parse_url("ftp://203.0.113.5:21").is_none());
    assert!(parse_line("203.0.113.5:0", ProxyProtocol::Http).is_none());
}
