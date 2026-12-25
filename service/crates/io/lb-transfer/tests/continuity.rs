//! What counts as a difference between the sender's digest and the recipient's: what is still valid and gone, never what
//! expired on the way, was renewed by a site or came with the recipient's first pages.

use std::collections::BTreeMap;

use lb_api::methods::cookies::cookie::{CookiePriority, SameSite};
use lb_api::methods::storage::clear::StorageType;
use lb_control::digest::{
    ConnectionMemory, ConnectionMemoryKind, ContinuityDigest, CookieShape, Sha256Hex, StorageShape,
};
use lb_profile_schema::EngineVersion;
use lb_transfer::continuity::compare;

const NOW: i64 = 1_798_000_000;

fn remembered(kind: ConnectionMemoryKind, site: &str, expires_minute: i64) -> ConnectionMemory {
    ConnectionMemory {
        kind,
        id: Sha256Hex(site.repeat(64)),
        expires_minute,
    }
}

fn digest(connections: Vec<ConnectionMemory>) -> ContinuityDigest {
    ContinuityDigest {
        engine: EngineVersion("159.0.8154.58".into()),
        surfaces: BTreeMap::new(),
        cookies: Vec::new(),
        storage: BTreeMap::new(),
        site_settings: Sha256Hex("0".repeat(64)),
        connections,
        catalog: Vec::new(),
    }
}

fn keys(before: Vec<ConnectionMemory>, after: Vec<ConnectionMemory>) -> Vec<String> {
    compare(&digest(before), &digest(after), NOW)
        .into_iter()
        .map(|difference| difference.key)
        .collect()
}

#[test]
fn a_forgotten_connection_is_a_difference() {
    let https = remembered(ConnectionMemoryKind::StrictTransport, "a", NOW + 60);
    let http3 = remembered(ConnectionMemoryKind::AlternativeService, "a", NOW + 60);
    let both = vec![https.clone(), http3];
    assert!(keys(both.clone(), both.clone()).is_empty());
    assert_eq!(
        keys(both, vec![https]),
        ["transfer.difference.site_settings"]
    );
}

#[test]
fn what_expired_or_was_learned_anew_is_none() {
    let expired = remembered(ConnectionMemoryKind::AlternativeService, "b", NOW - 60);
    let renewed = remembered(ConnectionMemoryKind::StrictTransport, "a", NOW + 6000);
    let before = remembered(ConnectionMemoryKind::StrictTransport, "a", NOW + 60);
    let learned = remembered(ConnectionMemoryKind::StrictTransport, "c", NOW + 60);
    assert!(keys(vec![expired, before], vec![renewed, learned]).is_empty());
}

fn cookie(name: &str, expires_minute: Option<i64>, created: i64) -> CookieShape {
    CookieShape {
        domain: "shop.test".into(),
        name: name.into(),
        path: "/".into(),
        partition_key: None,
        session: expires_minute.is_none(),
        expires_minute,
        created,
        http_only: true,
        secure: true,
        same_site: SameSite::Lax,
        priority: CookiePriority::Medium,
    }
}

fn with_cookies(cookies: Vec<CookieShape>) -> ContinuityDigest {
    ContinuityDigest {
        cookies,
        ..digest(Vec::new())
    }
}

#[test]
fn a_lost_cookie_is_a_difference_an_expired_or_renewed_one_is_none() {
    let before = with_cookies(vec![
        cookie("session", None, NOW - 900),
        cookie("lasting", Some(NOW + 600), NOW - 900),
        cookie("short", Some(NOW - 60), NOW - 900),
    ]);
    let renewed = cookie("lasting", Some(NOW + 6000), NOW);
    let after = with_cookies(vec![
        cookie("session", None, NOW - 900),
        renewed.clone(),
        cookie("first page", None, NOW),
    ]);
    assert!(compare(&before, &after, NOW).is_empty());
    let found = compare(&before, &with_cookies(vec![renewed]), NOW);
    assert_eq!(found[0].key, "transfer.difference.cookies");
    let args = BTreeMap::from([
        ("before".to_string(), "3".to_string()),
        ("missing".to_string(), "1".to_string()),
    ]);
    assert_eq!((found.len(), &found[0].args), (1, &args));
}

fn with_storage(origins: &[(&str, &[StorageType])]) -> ContinuityDigest {
    let shape = |kinds: &[StorageType]| StorageShape {
        kinds: kinds.to_vec(),
        keys: Sha256Hex(kinds.len().to_string().repeat(64)),
    };
    ContinuityDigest {
        storage: origins
            .iter()
            .map(|(origin, kinds)| ((*origin).to_string(), shape(kinds)))
            .collect(),
        ..digest(Vec::new())
    }
}

#[test]
fn a_lost_kind_of_storage_is_a_difference_a_further_one_is_none() {
    let (local, indexed) = (StorageType::LocalStorage, StorageType::IndexedDb);
    let less = with_storage(&[("https://a.test", &[local])]);
    let more = with_storage(&[
        ("https://a.test", &[local, indexed]),
        ("https://b.test", &[local]),
    ]);
    assert!(compare(&less, &more, NOW).is_empty());
    let found = compare(&more, &less, NOW);
    let origins: Vec<&String> = found
        .iter()
        .map(|difference| &difference.args["origin"])
        .collect();
    assert_eq!(origins, ["https://a.test", "https://b.test"]);
    assert!(
        found
            .iter()
            .all(|difference| difference.key == "transfer.difference.storage")
    );
}
