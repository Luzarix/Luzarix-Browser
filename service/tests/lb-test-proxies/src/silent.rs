//! A server that accepts connections and never answers (time limit tests).

use std::time::Duration;

use crate::TestServer;
use crate::serve::listen;

/// A silent server.
pub async fn silent_server() -> TestServer {
    listen(|stream, _| async move {
        tokio::time::sleep(Duration::from_secs(3_600)).await;
        drop(stream);
        Ok(())
    })
    .await
}
