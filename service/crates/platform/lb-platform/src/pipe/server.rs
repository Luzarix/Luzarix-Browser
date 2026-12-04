//! The server end of a named pipe (Windows).

use std::io;

use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};

use super::security::UserOnly;

/// A connection on the server side.
pub type ServerStream = NamedPipeServer;

/// The server of a named pipe: one instance per client, open to the current user and local clients only.
#[derive(Debug)]
pub struct PipeServer {
    name: String,
    next: NamedPipeServer,
}

impl PipeServer {
    /// Creates the first instance of `name` (`\\.\pipe\…`). Fails when another server owns the name — how a
    /// second copy of the service learns that one already runs.
    pub fn bind(name: &str) -> io::Result<PipeServer> {
        Ok(PipeServer {
            name: name.to_string(),
            next: create(name, true)?,
        })
    }

    /// Waits for the next client.
    pub async fn accept(&mut self) -> io::Result<ServerStream> {
        self.next.connect().await?;
        let connected = std::mem::replace(&mut self.next, create(&self.name, false)?);
        Ok(connected)
    }

    /// The name of the pipe.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The instance that waits for the next client (for checks of its access list).
    pub fn pending(&self) -> &NamedPipeServer {
        &self.next
    }
}

fn create(name: &str, first: bool) -> io::Result<NamedPipeServer> {
    let security = UserOnly::new()?;
    let mut attributes = security.attributes();
    let mut options = ServerOptions::new();
    options
        .first_pipe_instance(first)
        .reject_remote_clients(true);
    // SAFETY: `attributes` points at a descriptor that `security` keeps alive until after the call.
    unsafe { options.create_with_security_attributes_raw(name, (&raw mut attributes).cast()) }
}
