//! The DNS wire codec: exact queries, answers with compression and CNAME chains, error codes, and arbitrary bytes
//! that never panic.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use lb_upstream::dns_wire::{Answer, RecordType, WireError, answer, query};
use proptest::prelude::*;

#[test]
fn a_query_is_the_standard_message() {
    let bytes = query("Example.com.", RecordType::A).expect("query");
    let expected: Vec<u8> = [
        &[0, 0, 0x01, 0x00, 0, 1, 0, 0, 0, 0, 0, 0][..],
        &[7],
        b"Example",
        &[3],
        b"com",
        &[0, 0, 1, 0, 1],
    ]
    .concat();
    assert_eq!(bytes, expected);
    for bad in [
        "",
        "a..b",
        &"x".repeat(64),
        &format!("{}.com", "a.".repeat(130)),
        "ünï.com",
    ] {
        assert_eq!(
            query(bad, RecordType::Aaaa),
            Err(WireError::Name),
            "{bad:?}"
        );
    }
}

/// An answer to `www.example.com`: a CNAME to `example.com` (compressed), two A records and one AAAA record.
fn sample() -> Vec<u8> {
    let mut message = query("www.example.com", RecordType::A).expect("query");
    message[2] = 0x81;
    message[3] = 0x80;
    message[7] = 4;
    let record = |kind: u16, ttl: u32, data: &[u8], name: &[u8]| -> Vec<u8> {
        let mut out = name.to_vec();
        out.extend_from_slice(&kind.to_be_bytes());
        out.extend_from_slice(&[0, 1]);
        out.extend_from_slice(&ttl.to_be_bytes());
        out.extend_from_slice(&(data.len() as u16).to_be_bytes());
        out.extend_from_slice(data);
        out
    };
    message.extend(record(5, 300, &[0xC0, 16], &[0xC0, 12]));
    message.extend(record(1, 120, &[192, 0, 2, 1], &[0xC0, 16]));
    message.extend(record(1, 60, &[192, 0, 2, 2], &[0xC0, 16]));
    message.extend(record(28, 30, &Ipv6Addr::LOCALHOST.octets(), &[0xC0, 16]));
    message
}

#[test]
fn answers_give_the_addresses_of_the_asked_type() {
    let found = answer(&sample(), RecordType::A).expect("answer");
    assert_eq!(
        found,
        Answer {
            addresses: vec![
                IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1)),
                IpAddr::V4(Ipv4Addr::new(192, 0, 2, 2))
            ],
            ttl: 60,
        }
    );
    let six = answer(&sample(), RecordType::Aaaa).expect("answer");
    assert_eq!(six.addresses, vec![IpAddr::V6(Ipv6Addr::LOCALHOST)]);
    let mut missing = sample();
    missing[3] = 0x83;
    assert_eq!(answer(&missing, RecordType::A), Err(WireError::Code(3)));
    let mut question = sample();
    question[2] = 0x01;
    assert_eq!(answer(&question, RecordType::A), Err(WireError::NotAnswer));
    let whole = sample();
    for end in 0..whole.len() - 1 {
        assert!(
            answer(&whole[..end], RecordType::A).is_err(),
            "cut at {end}"
        );
    }
}

proptest! {
    #[test]
    fn arbitrary_bytes_never_panic(bytes in proptest::collection::vec(any::<u8>(), 0..512)) {
        let _ = answer(&bytes, RecordType::A);
        let _ = answer(&bytes, RecordType::Aaaa);
    }
}
