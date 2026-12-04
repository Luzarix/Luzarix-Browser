//! The DNS wire format (RFC 1035) for address lookups: a query for one name and record type, and the addresses and
//! the shortest TTL of an answer. Malformed answers are errors, never panics.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// The record types asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordType {
    /// IPv4 address (1).
    A,
    /// IPv6 address (28).
    Aaaa,
}

impl RecordType {
    fn code(self) -> u16 {
        match self {
            RecordType::A => 1,
            RecordType::Aaaa => 28,
        }
    }
}

/// The addresses of an answer.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Answer {
    /// Addresses of the asked type, in answer order.
    pub addresses: Vec<IpAddr>,
    /// The shortest TTL among them, in seconds (0 when there are none).
    pub ttl: u32,
}

/// Why an answer could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WireError {
    /// The name cannot be sent (empty label, label over 63 bytes, name over 253 bytes, not ASCII).
    Name,
    /// The answer ends early or points outside itself.
    Truncated,
    /// The server answered with an error code (3 = the name does not exist).
    Code(u8),
    /// The answer is not a response to a standard query.
    NotAnswer,
}

/// A query (id 0, recursion desired) for `name` and `kind`.
pub fn query(name: &str, kind: RecordType) -> Result<Vec<u8>, WireError> {
    let name = name.trim_end_matches('.');
    if name.is_empty() || name.len() > 253 || !name.is_ascii() {
        return Err(WireError::Name);
    }
    let mut out = Vec::with_capacity(18 + name.len());
    out.extend_from_slice(&[0, 0, 0x01, 0x00, 0, 1, 0, 0, 0, 0, 0, 0]);
    for label in name.split('.') {
        if label.is_empty() || label.len() > 63 {
            return Err(WireError::Name);
        }
        out.push(label.len() as u8);
        out.extend_from_slice(label.as_bytes());
    }
    out.push(0);
    out.extend_from_slice(&kind.code().to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
    Ok(out)
}

fn u16_at(message: &[u8], at: usize) -> Result<u16, WireError> {
    let bytes = message.get(at..at + 2).ok_or(WireError::Truncated)?;
    Ok(u16::from_be_bytes([bytes[0], bytes[1]]))
}

/// The offset after a (possibly compressed) name starting at `at`.
fn skip_name(message: &[u8], mut at: usize) -> Result<usize, WireError> {
    for _ in 0..128 {
        let length = *message.get(at).ok_or(WireError::Truncated)?;
        match length {
            0 => return Ok(at + 1),
            l if l & 0xC0 == 0xC0 => {
                message.get(at + 1).ok_or(WireError::Truncated)?;
                return Ok(at + 2);
            }
            l if l & 0xC0 == 0 => at += 1 + usize::from(l),
            _ => return Err(WireError::Truncated),
        }
    }
    Err(WireError::Truncated)
}

/// The addresses of type `kind` in an answer.
pub fn answer(message: &[u8], kind: RecordType) -> Result<Answer, WireError> {
    let flags = u16_at(message, 2)?;
    if flags & 0x8000 == 0 || (flags >> 11) & 0xF != 0 {
        return Err(WireError::NotAnswer);
    }
    let code = (flags & 0xF) as u8;
    if code != 0 {
        return Err(WireError::Code(code));
    }
    let questions = u16_at(message, 4)?;
    let answers = u16_at(message, 6)?;
    let mut at = 12;
    for _ in 0..questions {
        at = skip_name(message, at)? + 4;
    }
    let mut found = Answer::default();
    for _ in 0..answers {
        at = skip_name(message, at)?;
        let kind_code = u16_at(message, at)?;
        let ttl_bytes = message.get(at + 4..at + 8).ok_or(WireError::Truncated)?;
        let ttl = u32::from_be_bytes([ttl_bytes[0], ttl_bytes[1], ttl_bytes[2], ttl_bytes[3]]);
        let length = usize::from(u16_at(message, at + 8)?);
        let data = message
            .get(at + 10..at + 10 + length)
            .ok_or(WireError::Truncated)?;
        at += 10 + length;
        let address = match (kind_code, data.len()) {
            (1, 4) if kind == RecordType::A => {
                IpAddr::V4(Ipv4Addr::new(data[0], data[1], data[2], data[3]))
            }
            (28, 16) if kind == RecordType::Aaaa => {
                let mut octets = [0u8; 16];
                octets.copy_from_slice(data);
                IpAddr::V6(Ipv6Addr::from(octets))
            }
            _ => continue,
        };
        found.ttl = if found.addresses.is_empty() {
            ttl
        } else {
            found.ttl.min(ttl)
        };
        found.addresses.push(address);
    }
    Ok(found)
}
