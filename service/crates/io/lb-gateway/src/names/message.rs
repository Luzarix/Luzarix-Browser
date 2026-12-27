//! What the names of a route need of a DNS message (RFC 1035): its number, how long it may be kept, and the same
//! message some time later. A message that cannot be read is passed on, only never kept.

use std::time::Duration;

/// The type of an IPv6 address (AAAA).
const IPV6_ADDRESS: u16 = 28;
/// The record that carries options of the connection (EDNS), not data: its lifetime field means something else.
const OPTIONS: u16 = 41;
/// The longest an answer is kept, whatever it allows.
const LONGEST: Duration = Duration::from_secs(3600);

/// A message without its number: equal for two askings of the same question.
pub(super) fn question(query: &[u8]) -> Vec<u8> {
    query.get(2..).unwrap_or_default().to_vec()
}

/// `message` with the number of `query`.
pub(super) fn numbered(mut message: Vec<u8>, query: &[u8]) -> Vec<u8> {
    if let (Some(number), Some(place)) = (query.get(..2), message.get_mut(..2)) {
        place.copy_from_slice(number);
    }
    message
}

/// Whether `query` asks for the IPv6 addresses of a name.
pub(super) fn asks_ipv6(query: &[u8]) -> bool {
    let kind = after_name(query, 12).and_then(|at| u16_at(query, at));
    u16_at(query, 4) == Some(1) && kind == Some(IPV6_ADDRESS)
}

/// The name `query` asks for.
pub(super) fn host(query: &[u8]) -> Option<String> {
    let mut labels = Vec::new();
    let mut at = 12;
    loop {
        let length = usize::from(*query.get(at)?);
        if length == 0 {
            return Some(labels.join("."));
        }
        labels.push(String::from_utf8_lossy(query.get(at + 1..at + 1 + length)?).into_owned());
        at += 1 + length;
    }
}

/// The answer to `query` that there is no such name.
pub(super) fn no_such_name(query: &[u8]) -> Vec<u8> {
    let mut answer = none(query);
    if let Some(code) = answer.get_mut(3) {
        *code |= 3;
    }
    answer
}

/// The answer to `query` that its name has no such records.
pub(super) fn none(query: &[u8]) -> Vec<u8> {
    let end = after_name(query, 12).map_or(query.len(), |at| query.len().min(at + 4));
    let mut answer = query[..end].to_vec();
    if let Some(head) = answer.get_mut(2..12) {
        // An answer (the wish for recursion stays), recursion available, no error; the question and nothing else.
        head.copy_from_slice(&[0x80 | (head[0] & 0x01), 0x80, 0, 1, 0, 0, 0, 0, 0, 0]);
    }
    answer
}

fn u16_at(message: &[u8], at: usize) -> Option<u16> {
    let bytes = message.get(at..at + 2)?;
    Some(u16::from_be_bytes([bytes[0], bytes[1]]))
}

fn u32_at(message: &[u8], at: usize) -> Option<u32> {
    let bytes = message.get(at..at + 4)?;
    Some(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

/// The offset after the name at `at`, which may end in a pointer.
fn after_name(message: &[u8], mut at: usize) -> Option<usize> {
    loop {
        match *message.get(at)? {
            0 => return Some(at + 1),
            length if length >= 0xC0 => return Some(at + 2),
            length => at += 1 + usize::from(length),
        }
    }
}

/// Where the lifetimes of the records stand; None for a message that ends early.
fn lifetimes(message: &[u8]) -> Option<Vec<usize>> {
    let mut at = 12;
    for _ in 0..u16_at(message, 4)? {
        at = after_name(message, at)? + 4;
    }
    let mut records = 0;
    for count in [6, 8, 10] {
        records += usize::from(u16_at(message, count)?);
    }
    let mut found = Vec::new();
    for _ in 0..records {
        at = after_name(message, at)?;
        if u16_at(message, at)? != OPTIONS {
            found.push(at + 4);
        }
        at += 10 + usize::from(u16_at(message, at + 8)?);
    }
    (at <= message.len()).then_some(found)
}

/// The largest answer whoever asked `query` takes over UDP: what the options of the query say, or else the 512 bytes of
/// RFC 1035, which is Chrome's limit too.
pub(crate) fn udp_room(query: &[u8]) -> usize {
    let options = || {
        let mut at = 12;
        for _ in 0..u16_at(query, 4)? {
            at = after_name(query, at)? + 4;
        }
        // A question has no other records before its options.
        let at = after_name(query, at)?;
        (u16_at(query, at)? == OPTIONS).then(|| u16_at(query, at + 2))?
    };
    usize::from(options().unwrap_or_default()).max(512)
}

/// How long `answer` may be kept: the shortest lifetime of its records. None for a failure, or an answer without any.
pub(super) fn lasts(answer: &[u8]) -> Option<Duration> {
    let known = matches!(answer.get(3)? & 0x0F, 0 | 3);
    let shortest = lifetimes(answer)?
        .into_iter()
        .filter_map(|at| u32_at(answer, at))
        .min()?;
    (known && shortest > 0).then(|| Duration::from_secs(shortest.into()).min(LONGEST))
}

/// `answer` as a name server gives it `age` after it came: its records live that much shorter.
pub(super) fn aged(mut answer: Vec<u8>, age: Duration) -> Vec<u8> {
    let seconds = u32::try_from(age.as_secs()).unwrap_or(u32::MAX);
    for at in lifetimes(&answer).unwrap_or_default() {
        if let Some(left) = u32_at(&answer, at) {
            answer[at..at + 4].copy_from_slice(&left.saturating_sub(seconds).to_be_bytes());
        }
    }
    answer
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An answer with two addresses that live 300 and 60 seconds and an EDNS record.
    fn message() -> Vec<u8> {
        let mut out =
            b"\x12\x34\x81\x80\0\x01\0\x02\0\0\0\x01\x04shop\x04test\0\0\x01\0\x01".to_vec();
        for life in [300u32, 60] {
            out.extend_from_slice(b"\xC0\x0C\0\x01\0\x01");
            out.extend_from_slice(&life.to_be_bytes());
            out.extend_from_slice(b"\0\x04\xCB\0\x71\x07");
        }
        out.extend_from_slice(b"\0\0\x29\x04\xD0\0\0\0\x05\0\0");
        out
    }

    #[test]
    fn an_answer_lasts_as_long_as_its_shortest_record() {
        assert_eq!(lasts(&message()), Some(Duration::from_secs(60)));
        let mut failed = message();
        failed[3] = 0x82;
        assert_eq!(lasts(&failed), None);
        for end in 0..message().len() {
            assert_eq!(lasts(&message()[..end]), None, "{end}");
        }
    }

    #[test]
    fn an_answer_ages_and_keeps_its_options() {
        let later = aged(message(), Duration::from_secs(20));
        assert_eq!(lasts(&later), Some(Duration::from_secs(40)));
        assert_eq!(later[later.len() - 11..], message()[later.len() - 11..]);
        assert_eq!(lasts(&aged(message(), Duration::from_secs(90))), None);
    }

    #[test]
    fn the_same_question_is_recognised_by_all_but_its_number() {
        let (one, other) = (b"\x01\x02rest".as_slice(), b"\x03\x04rest".as_slice());
        assert_eq!(question(one), question(other));
        assert_eq!(numbered(b"\0\0answer".to_vec(), other), b"\x03\x04answer");
        assert_eq!(question(b"\x01"), b"");
    }

    #[test]
    fn an_asker_says_how_much_it_takes_over_udp() {
        let plain = b"\x12\x34\x01\0\0\x01\0\0\0\0\0\0\x04shop\x04test\0\0\x01\0\x01".to_vec();
        assert_eq!(udp_room(&plain), 512, "Chrome");
        let mut with_options = plain.clone();
        with_options[11] = 1;
        with_options.extend_from_slice(b"\0\0\x29\x04\xD0\0\0\0\0\0\0");
        assert_eq!(udp_room(&with_options), 1232);
        for end in 0..with_options.len() {
            assert!(udp_room(&with_options[..end]) >= 512);
        }
    }

    #[test]
    fn a_question_for_ipv6_is_answered_with_none() {
        let query = b"\x12\x34\x01\0\0\x01\0\0\0\0\0\x01\x04shop\x04test\0\0\x1C\0\x01\0\0\x29\x04\xD0\0\0\0\0\0\0";
        assert!(asks_ipv6(query));
        let expected = b"\x12\x34\x81\x80\0\x01\0\0\0\0\0\0\x04shop\x04test\0\0\x1C\0\x01";
        assert_eq!(none(query), expected);
        let mut other = query.to_vec();
        other[24] = 0x01;
        assert!(!asks_ipv6(&other), "the IPv4 address");
        for end in 0..query.len() {
            let _ = (asks_ipv6(&query[..end]), none(&query[..end]));
        }
    }
}
