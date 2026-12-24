//! What counts as a difference between the sender's digest and the recipient's in the remembered connections: a fact
//! that is still valid and gone, never one that expired on the way or was learned at the recipient's.

use std::collections::BTreeMap;

use lb_control::digest::{ConnectionMemory, ConnectionMemoryKind, ContinuityDigest, Sha256Hex};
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
