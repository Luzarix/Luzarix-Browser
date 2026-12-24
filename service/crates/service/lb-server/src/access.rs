//! Where a client is: a program on this computer (the user's pipe or socket) or a client of the network.

/// Where a client is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Access {
    /// A program of this user on this computer.
    Local,
    /// A client that came over the network with the token.
    Network {
        /// It connected from this computer.
        same_computer: bool,
    },
}

impl Access {
    /// Whether the client came over the network.
    pub fn is_network(self) -> bool {
        matches!(self, Access::Network { .. })
    }
}
