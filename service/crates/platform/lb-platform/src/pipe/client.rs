//! The client end of a named pipe (Windows).

use std::io;
use std::time::{Duration, Instant};

use tokio::net::windows::named_pipe::{ClientOptions, NamedPipeClient};

/// A connection on the client side.
pub type ClientStream = NamedPipeClient;

const ERROR_PIPE_BUSY: i32 = 231;
const RETRY: Duration = Duration::from_millis(50);

/// Connects to the pipe `name`, waiting up to `timeout` for the server to appear or for a free instance.
pub async fn connect(name: &str, timeout: Duration) -> io::Result<ClientStream> {
    let deadline = Instant::now() + timeout;
    loop {
        match ClientOptions::new().open(name) {
            Ok(client) => return Ok(client),
            Err(error) if retryable(&error) && Instant::now() < deadline => {
                tokio::time::sleep(RETRY).await;
            }
            Err(error) => return Err(error),
        }
    }
}

fn retryable(error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::NotFound || error.raw_os_error() == Some(ERROR_PIPE_BUSY)
}
