//! The length-delimited fields of a protobuf message: all a CRX3 header is made of.

/// Fields `(number, bytes)` in order; None when the message is damaged. Fields of other wire types are passed over.
pub(crate) fn fields(message: &[u8]) -> Option<Vec<(u64, &[u8])>> {
    let mut rest = message;
    let mut found = Vec::new();
    while !rest.is_empty() {
        let tag = varint(&mut rest)?;
        match tag & 7 {
            0 => {
                varint(&mut rest)?;
            }
            1 => rest = rest.get(8..)?,
            2 => {
                let length = usize::try_from(varint(&mut rest)?).ok()?;
                found.push((tag >> 3, rest.get(..length)?));
                rest = &rest[length..];
            }
            5 => rest = rest.get(4..)?,
            _ => return None,
        }
    }
    Some(found)
}

fn varint(rest: &mut &[u8]) -> Option<u64> {
    let mut value = 0u64;
    for shift in (0..64).step_by(7) {
        let (&byte, tail) = rest.split_first()?;
        *rest = tail;
        value |= u64::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            return Some(value);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_come_in_order_and_damage_is_noticed() {
        let message = [
            0x12, 2, b'a', b'b', 0x08, 0x96, 0x01, 0x82, 0xf1, 0x04, 1, b'c',
        ];
        let expected: Vec<(u64, &[u8])> = vec![(2, b"ab"), (10_000, b"c")];
        assert_eq!(fields(&message), Some(expected));
        assert_eq!(fields(&[0x12, 9, b'a']), None);
        assert_eq!(fields(&[0xff; 12]), None);
        assert_eq!(fields(&[0x13]), None);
        assert_eq!(fields(&[]), Some(Vec::new()));
    }
}
