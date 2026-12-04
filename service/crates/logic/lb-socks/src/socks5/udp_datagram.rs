//! The header of a UDP datagram through a relay: `RSV(2) FRAG ATYP DST.ADDR DST.PORT DATA`.

use crate::address::Destination;
use crate::error::{SocksError, SocksResult, need};

/// The header of a relayed datagram.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UdpHeader {
    /// Fragment number (0 = a whole datagram; relays may drop fragments).
    pub fragment: u8,
    /// Where the payload goes (client → relay) or comes from (relay → client).
    pub destination: Destination,
}

impl UdpHeader {
    /// Reads the header; the payload is `buffer[used..]`.
    pub fn parse(buffer: &[u8]) -> SocksResult<(UdpHeader, usize)> {
        need(buffer, 3)?;
        if buffer[0] != 0 || buffer[1] != 0 {
            return Err(SocksError::Reserved(buffer[0] | buffer[1]));
        }
        let (destination, used) = Destination::parse(&buffer[3..])?;
        Ok((
            UdpHeader {
                fragment: buffer[2],
                destination,
            },
            3 + used,
        ))
    }

    /// Writes the header (the caller appends the payload).
    pub fn write(&self, out: &mut Vec<u8>) -> SocksResult<()> {
        out.extend_from_slice(&[0, 0, self.fragment]);
        self.destination.write(out)
    }
}
