//! Username / password authentication (RFC 1929): `VER ULEN UNAME PLEN PASSWD` and `VER STATUS`. Names and
//! passwords are bytes (the RFC does not fix an encoding).

use crate::error::{SocksError, SocksResult, need, short_len};

/// The version byte of the sub-negotiation.
pub const AUTH_VERSION: u8 = 1;

/// The client's credentials.
#[derive(Clone, PartialEq, Eq)]
pub struct UserPass {
    /// User name (1–255 bytes).
    pub username: Vec<u8>,
    /// Password (0–255 bytes).
    pub password: Vec<u8>,
}

impl std::fmt::Debug for UserPass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UserPass")
            .field("username", &self.username.len())
            .field("password", &"…")
            .finish()
    }
}

impl UserPass {
    /// Reads credentials.
    pub fn parse(buffer: &[u8]) -> SocksResult<(UserPass, usize)> {
        need(buffer, 2)?;
        if buffer[0] != AUTH_VERSION {
            return Err(SocksError::Version(buffer[0]));
        }
        let user_len = usize::from(buffer[1]);
        if user_len == 0 {
            return Err(SocksError::Empty("user name"));
        }
        need(buffer, 3 + user_len)?;
        let pass_len = usize::from(buffer[2 + user_len]);
        let end = 3 + user_len + pass_len;
        need(buffer, end)?;
        let username = buffer[2..2 + user_len].to_vec();
        let password = buffer[3 + user_len..end].to_vec();
        Ok((UserPass { username, password }, end))
    }

    /// Writes credentials.
    pub fn write(&self, out: &mut Vec<u8>) -> SocksResult<()> {
        if self.username.is_empty() {
            return Err(SocksError::Empty("user name"));
        }
        let user_len = short_len("user name", &self.username)?;
        let pass_len = short_len("password", &self.password)?;
        out.extend_from_slice(&[AUTH_VERSION, user_len]);
        out.extend_from_slice(&self.username);
        out.push(pass_len);
        out.extend_from_slice(&self.password);
        Ok(())
    }
}

/// The server's verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuthStatus {
    /// Accepted (status 0); any other status is a refusal.
    pub success: bool,
}

impl AuthStatus {
    /// Reads a verdict.
    pub fn parse(buffer: &[u8]) -> SocksResult<(AuthStatus, usize)> {
        need(buffer, 2)?;
        if buffer[0] != AUTH_VERSION {
            return Err(SocksError::Version(buffer[0]));
        }
        Ok((
            AuthStatus {
                success: buffer[1] == 0,
            },
            2,
        ))
    }

    /// Writes a verdict.
    pub fn write(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&[AUTH_VERSION, if self.success { 0 } else { 1 }]);
    }
}
