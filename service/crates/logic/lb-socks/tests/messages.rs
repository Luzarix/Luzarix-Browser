//! Every message survives write → parse; every proper prefix asks for more bytes; arbitrary bytes never panic.

use std::net::{Ipv4Addr, Ipv6Addr};

use lb_socks::socks4::{Command4, Reply4, Request4, Target4};
use lb_socks::socks5::auth::{AuthStatus, UserPass};
use lb_socks::socks5::greeting::{Greeting, Method, MethodSelection};
use lb_socks::socks5::reply::{Reply, ReplyCode};
use lb_socks::socks5::request::{Command, Request};
use lb_socks::socks5::udp_datagram::UdpHeader;
use lb_socks::{Address, Destination, SocksError};
use proptest::prelude::*;

fn address() -> impl Strategy<Value = Address> {
    prop_oneof![
        any::<[u8; 4]>().prop_map(|o| Address::V4(Ipv4Addr::from(o))),
        any::<[u8; 16]>().prop_map(|o| Address::V6(Ipv6Addr::from(o))),
        "[a-z0-9.-]{1,60}".prop_map(Address::Domain),
    ]
}

fn destination() -> impl Strategy<Value = Destination> {
    (address(), any::<u16>()).prop_map(|(address, port)| Destination { address, port })
}

/// A parse function of the crate.
type Parser<T> = fn(&[u8]) -> lb_socks::SocksResult<(T, usize)>;

/// Writes, parses back, and checks that every proper prefix is incomplete.
fn round_trip<T: PartialEq + std::fmt::Debug>(bytes: &[u8], parse: Parser<T>, value: &T) {
    let (parsed, used) = parse(bytes).expect("parses");
    assert_eq!(&parsed, value);
    assert_eq!(used, bytes.len());
    for cut in 0..bytes.len() {
        assert!(
            matches!(parse(&bytes[..cut]), Err(SocksError::Incomplete(_))),
            "prefix of {cut} bytes"
        );
    }
}

proptest! {
    #[test]
    fn greetings(methods in proptest::collection::vec(any::<u8>(), 1..20)) {
        let greeting = Greeting { methods: methods.into_iter().map(Method::from_byte).collect() };
        let mut bytes = Vec::new();
        greeting.write(&mut bytes).expect("writes");
        round_trip(&bytes, Greeting::parse, &greeting);
        let selection = MethodSelection { method: greeting.methods[0] };
        let mut bytes = Vec::new();
        selection.write(&mut bytes);
        round_trip(&bytes, MethodSelection::parse, &selection);
    }

    #[test]
    fn credentials(username in proptest::collection::vec(any::<u8>(), 1..255), password in proptest::collection::vec(any::<u8>(), 0..255), ok in any::<bool>()) {
        let credentials = UserPass { username, password };
        let mut bytes = Vec::new();
        credentials.write(&mut bytes).expect("writes");
        round_trip(&bytes, UserPass::parse, &credentials);
        let status = AuthStatus { success: ok };
        let mut bytes = Vec::new();
        status.write(&mut bytes);
        round_trip(&bytes, AuthStatus::parse, &status);
    }

    #[test]
    fn requests_replies_and_datagrams(destination in destination(), command in 0usize..3, code in any::<u8>(), fragment in any::<u8>()) {
        let command = [Command::Connect, Command::Bind, Command::UdpAssociate][command];
        let request = Request { command, destination: destination.clone() };
        let mut bytes = Vec::new();
        request.write(&mut bytes).expect("writes");
        round_trip(&bytes, Request::parse, &request);
        let reply = Reply { code: ReplyCode::from_byte(code), bound: destination.clone() };
        let mut bytes = Vec::new();
        reply.write(&mut bytes).expect("writes");
        round_trip(&bytes, Reply::parse, &reply);
        let header = UdpHeader { fragment, destination };
        let mut bytes = Vec::new();
        header.write(&mut bytes).expect("writes");
        round_trip(&bytes, UdpHeader::parse, &header);
    }

    #[test]
    fn socks4_requests(port in any::<u16>(), ip in any::<[u8; 4]>(), user in "[a-z]{0,20}", domain in proptest::option::of("[a-z.]{1,40}"), bind in any::<bool>()) {
        let target = match domain {
            Some(name) => Target4::Domain(name),
            None if ip[0] == 0 && ip[1] == 0 && ip[2] == 0 => Target4::Ip(Ipv4Addr::new(1, 2, 3, 4)),
            None => Target4::Ip(Ipv4Addr::from(ip)),
        };
        let request = Request4 { command: if bind { Command4::Bind } else { Command4::Connect }, port, target, user_id: user.into_bytes() };
        let mut bytes = Vec::new();
        request.write(&mut bytes).expect("writes");
        round_trip(&bytes, Request4::parse, &request);
        let reply = Reply4 { code: Reply4::GRANTED, port, ip: Ipv4Addr::from(ip) };
        let mut bytes = Vec::new();
        reply.write(&mut bytes);
        round_trip(&bytes, Reply4::parse, &reply);
    }

    #[test]
    fn arbitrary_bytes_never_panic(bytes in proptest::collection::vec(any::<u8>(), 0..600)) {
        let _ = Greeting::parse(&bytes);
        let _ = MethodSelection::parse(&bytes);
        let _ = UserPass::parse(&bytes);
        let _ = AuthStatus::parse(&bytes);
        let _ = Request::parse(&bytes);
        let _ = Reply::parse(&bytes);
        let _ = UdpHeader::parse(&bytes);
        let _ = Request4::parse(&bytes);
        let _ = Reply4::parse(&bytes);
    }
}

#[test]
fn malformed_messages_are_typed_errors() {
    assert_eq!(Greeting::parse(&[4, 1, 0]), Err(SocksError::Version(4)));
    assert_eq!(
        Greeting::parse(&[5, 0]),
        Err(SocksError::Empty("method list"))
    );
    assert_eq!(
        Request::parse(&[5, 9, 0, 1, 1, 2, 3, 4, 0, 80]),
        Err(SocksError::Command(9))
    );
    assert_eq!(
        Request::parse(&[5, 1, 7, 1, 1, 2, 3, 4, 0, 80]),
        Err(SocksError::Reserved(7))
    );
    assert_eq!(
        Request::parse(&[5, 1, 0, 9, 1, 2, 3, 4, 0, 80]),
        Err(SocksError::AddressType(9))
    );
    assert_eq!(
        Request::parse(&[5, 1, 0, 3, 0, 0, 80]),
        Err(SocksError::Domain)
    );
    assert_eq!(
        Request::parse(&[5, 1, 0, 3, 2, 0xff, 0xfe, 0, 80]),
        Err(SocksError::Domain)
    );
    let long = Destination {
        address: Address::Domain("a".repeat(256)),
        port: 1,
    };
    assert_eq!(
        long.write(&mut Vec::new()),
        Err(SocksError::TooLong("domain"))
    );
    let mut user_too_long = vec![4, 1, 0, 80, 1, 2, 3, 4];
    user_too_long.extend(std::iter::repeat_n(b'x', 300));
    assert_eq!(
        Request4::parse(&user_too_long),
        Err(SocksError::TooLong("user id"))
    );
}
