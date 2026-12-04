//! Unix sockets with mode 0600 (macOS). Verified on macOS: no.

use std::io;
use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, Instant};

use tokio::net::{UnixListener, UnixStream};

/// A connection on the server side.
pub type ServerStream = UnixStream;

/// A connection on the client side.
pub type ClientStream = UnixStream;

/// The server of a Unix socket open to the current user only.
#[derive(Debug)]
pub struct PipeServer {
    name: String,
    listener: UnixListener,
}

impl PipeServer {
    /// Binds the socket at `name`; a stale socket file without a server is replaced.
    pub fn bind(name: &str) -> io::Result<PipeServer> {
        if std::os::unix::net::UnixStream::connect(name).is_ok() {
            return Err(io::Error::new(
                io::ErrorKind::AddrInUse,
                "another server owns the socket",
            ));
        }
        let _ = std::fs::remove_file(name);
        let listener = UnixListener::bind(name)?;
        std::fs::set_permissions(name, std::fs::Permissions::from_mode(0o600))?;
        Ok(PipeServer {
            name: name.to_string(),
            listener,
        })
    }

    /// Waits for the next client.
    pub async fn accept(&mut self) -> io::Result<ServerStream> {
        Ok(self.listener.accept().await?.0)
    }

    /// The path of the socket.
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// Connects to the socket `name`, waiting up to `timeout` for it to appear.
pub async fn connect(name: &str, timeout: Duration) -> io::Result<ClientStream> {
    let deadline = Instant::now() + timeout;
    loop {
        match UnixStream::connect(name).await {
            Ok(stream) => return Ok(stream),
            Err(_) if Instant::now() < deadline => {
                tokio::time::sleep(Duration::from_millis(50)).await
            }
            Err(error) => return Err(error),
        }
    }
}

/// The current user's id, which names per-user endpoints.
pub fn current_user_sid() -> io::Result<String> {
    // SAFETY: getuid has no preconditions and cannot fail.
    Ok(unsafe { libc::getuid() }.to_string())
}
