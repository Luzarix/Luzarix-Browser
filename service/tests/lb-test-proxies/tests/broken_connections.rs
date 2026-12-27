//! The end of a connection reaches the engine as it was: one a site closed is closed, one that broke is reset. Closed in
//! order, half of an answer without a length would pass for a whole one.

mod common;

use std::io::{self, ErrorKind};

use common::{by_name, engine, gateway, settings, table};
use lb_test_proxies::serve::listen;
use lb_upstream::direct;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

const HALF: &[u8] = b"half of an answer";

/// What the engine reads of a site that sends [`HALF`] and closes the connection or breaks it off.
async fn read(breaks: bool) -> (Vec<u8>, io::Result<usize>) {
    let site = listen(move |mut stream, _| async move {
        stream.write_all(HALF).await?;
        // Until the engine has it: a reset takes along what nobody has read yet.
        stream.read_u8().await?;
        if breaks {
            stream.set_zero_linger()?;
        }
        Ok(())
    })
    .await;
    let (_gateway, listener, token) = gateway(direct(&settings(table()))).await;
    let client = engine(&listener, &token);
    let mut stream = client
        .connect(&by_name(site.address))
        .await
        .expect("connection");
    let mut half = vec![0u8; HALF.len()];
    stream.read_exact(&mut half).await.expect("the first half");
    stream.write_u8(1).await.expect("heard");
    let end = stream.read(&mut [0u8; 8]).await;
    (half, end)
}

#[tokio::test]
async fn a_closed_connection_is_closed() {
    let (half, end) = read(false).await;
    assert_eq!(half, HALF);
    assert_eq!(end.expect("an end in order"), 0);
}

#[tokio::test]
async fn a_broken_connection_is_reset() {
    let (half, end) = read(true).await;
    assert_eq!(half, HALF);
    let error = end.expect_err("not an end in order");
    assert_eq!(error.kind(), ErrorKind::ConnectionReset, "{error}");
}
